// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! `kavach run --watch` (spec 10.5): runs the program, and each time a
//! file it is built from or read while it ran changes (`watched.rs`),
//! stops it and runs it again, saying why. The files are looked at a few
//! times a second, so no outside library is needed to watch them.

use crate::arguments;
use crate::watched::{Changes, Looker, home};
use kavach_driver::Compiled;
use std::fs::File;
use std::path::{Path, PathBuf};
use std::process::{Child, Command, ExitCode};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};
use std::time::Duration;

/// The variable naming the file a program run by `--watch` notes the
/// files it reads in (`kavach_runtime_core::reads`).
pub(crate) const READS: &str = "KAVACH_WATCH_READS";

/// The variable naming the file a watching process holds locked while it
/// lives. The program it runs waits for the lock, and ends when it gets it:
/// the system frees it however the watching process ends, also when it is
/// killed, and the program would else live on, its port taken.
pub(crate) const HELD: &str = "KAVACH_WATCH_HELD";

/// A locked file for [`HELD`], and where it is; `None` where the system
/// gives none.
pub(crate) fn hold() -> Option<(File, PathBuf)> {
    let path = std::env::temp_dir().join(format!("kavach-held-{}.txt", std::process::id()));
    let file = File::create(&path).ok()?;
    file.lock().ok()?;
    Some((file, path))
}

/// Ends this process when the one watching it ends, if one is.
pub(crate) fn end_with_watcher() {
    let Some(path) = std::env::var_os(HELD) else {
        return;
    };
    let Ok(file) = File::open(&path) else { return };
    std::thread::spawn(move || {
        if file.lock().is_ok() {
            let _ = std::fs::remove_file(path);
            std::process::exit(1);
        }
    });
}

/// `kavach run --watch …`; `None` for any other command.
pub(crate) fn watch(args: &[String]) -> Option<ExitCode> {
    if args.first().map(String::as_str) != Some("run") {
        return None;
    }
    // `--watch` is Kavach's own only before the file (as `--native` is).
    let at = args[1..]
        .iter()
        .take_while(|a| a.starts_with("--") && *a != "--")
        .position(|a| a == "--watch")?
        + 1;
    let mut once = args.to_vec();
    once.remove(at);
    let me = std::env::current_exe().ok()?;
    let log = std::env::temp_dir().join(format!("kavach-watch-{}.txt", std::process::id()));
    let file = once
        .iter()
        .find(|a| a.ends_with(".kav"))
        .map(String::as_str);
    let mut looker = Looker::new(home(file), watched(&once), Some(log.clone()));
    let held = hold();
    let held = held.as_ref().map(|(_, path)| path.as_path());
    let mut child = start(&me, &once, &log, held);
    loop {
        std::thread::sleep(Duration::from_millis(300));
        let Some(changes) = looker.poll() else {
            continue;
        };
        if let Some(c) = child.as_mut() {
            let _ = c.kill();
            let _ = c.wait();
        }
        // The program may embed other files now, and reads them again.
        looker.restart(watched(&once));
        eprintln!("-- running again: {} changed", changes.shown());
        child = start(&me, &once, &log, held);
    }
}

fn start(me: &Path, args: &[String], log: &Path, held: Option<&Path>) -> Option<Child> {
    let mut command = Command::new(me);
    command.args(args).env(READS, log);
    if let Some(held) = held {
        command.env(HELD, held);
    }
    command.spawn().ok()
}

/// What to watch: the project's source folder (spec 10.3) and
/// `kavach.toml`; with a file given, the source folder it is in, or its
/// own folder.
pub(crate) fn folders(args: &[String]) -> Vec<PathBuf> {
    if let Some(file) = args.iter().find(|a| a.ends_with(".kav")) {
        let full = std::path::absolute(file).unwrap_or_else(|_| PathBuf::from(file));
        let layout = crate::project::layout(&kavach_driver::root_of(&full));
        if layout.root.join("kavach.toml").is_file() && layout.holds(&full) {
            return vec![layout.source];
        }
        let folder = Path::new(file).parent().unwrap_or(Path::new("."));
        let folder = if folder.as_os_str().is_empty() {
            Path::new(".")
        } else {
            folder
        };
        return vec![folder.to_path_buf()];
    }
    match crate::project::root() {
        Some(root) => vec![
            crate::project::layout(&root).source,
            root.join("kavach.toml"),
        ],
        None => vec![PathBuf::from(".")],
    }
}

/// The folders to watch, and the files the program embeds (spec 10.16)
/// as it is now; none of those when it can't be read.
fn watched(args: &[String]) -> Vec<PathBuf> {
    let mut out = folders(args);
    let entry = match args.iter().find(|a| a.ends_with(".kav")) {
        Some(file) => PathBuf::from(file),
        None => match crate::project::root() {
            Some(root) => crate::project::layout(&root).main,
            None => return out,
        },
    };
    if let Ok(c) = crate::read(&entry.to_string_lossy()) {
        out.extend(c.embedded_files);
    }
    out
}

/// `kavach run --hot file.kav [args…]` (spec 10.5): runs the program in
/// the interpreter, and each time a file changes, has it swap in its
/// changed functions; a change of more than function bodies runs it again
/// from its start.
pub(crate) fn hot(path: &str, rest: &[&str]) -> ExitCode {
    kavach_runtime_core::reads::start(None);
    let sources = folders(&[path.to_string()]);
    let home = home(Some(path));
    // Asked once: a program running hot may stop reading them.
    let mut given: Option<Vec<String>> = None;
    loop {
        let program: &Compiled = match crate::project::startable(path) {
            Ok(c) => Box::leak(Box::new(c)),
            Err(code) => return code,
        };
        let args = match given
            .take()
            .map_or_else(|| arguments::of(program, path, rest), Ok)
        {
            Ok(args) => given.insert(args),
            Err(code) => return code,
        };
        kavach_pipeline::give_shaders(program, false);
        // And the files it embeds (spec 10.16), and those it reads.
        let mut build = sources.clone();
        build.extend(program.embedded_files.iter().cloned());
        let mut looker = Looker::new(home.clone(), build, None);
        let changed = Arc::<AtomicBool>::default();
        let done = Arc::<AtomicBool>::default();
        let waiting = Arc::new(Mutex::new(Changes::default()));
        let (seen, ended, noted) = (changed.clone(), done.clone(), waiting.clone());
        std::thread::spawn(move || {
            while !ended.load(Ordering::Acquire) {
                std::thread::sleep(Duration::from_millis(300));
                if let Some(c) = looker.poll() {
                    noted.lock().unwrap_or_else(|e| e.into_inner()).add(c);
                    seen.store(true, Ordering::Release);
                }
            }
        });
        let (source, taken) = (path.to_string(), waiting.clone());
        let load = Box::new(move || reload(&source, &taken));
        let restart = Arc::new(Mutex::new(None));
        let reloader = kavach_interp::Reloader {
            changed,
            load,
            restart: restart.clone(),
        };
        let output = kavach_interp::run_hot(program, args, reloader);
        done.store(true, Ordering::Release);
        let why = restart.lock().unwrap_or_else(|e| e.into_inner()).take();
        match why {
            Some(why) => eprintln!("-- running again: {why}"),
            None => return ExitCode::from(u8::try_from(output.exit_code).unwrap_or(1)),
        }
    }
}

/// What a change gives a program running hot: a file it read changed,
/// so it runs again; or it checked again, to swap in its functions, with
/// its pipelines' shaders written again, so a changed `gpu fn` rebuilds
/// the pipelines that use it.
fn reload(source: &str, waiting: &Mutex<Changes>) -> kavach_interp::Reload {
    use kavach_interp::Reload;
    let changes = std::mem::take(&mut *waiting.lock().unwrap_or_else(|e| e.into_inner()));
    let names = changes.shown();
    if changes.read {
        return Reload::Restart(format!("{names} changed"));
    }
    match crate::load(source) {
        Ok(c) => {
            let c: &'static Compiled = Box::leak(Box::new(c));
            kavach_pipeline::give_shaders(c, false);
            Reload::Checked(c, names)
        }
        Err(_) => {
            eprintln!("-- {names} changed and has errors: the program goes on as it was");
            Reload::Keep
        }
    }
}
