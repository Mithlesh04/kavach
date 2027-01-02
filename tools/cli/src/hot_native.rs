// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! `kavach run --hot --native file.kav [args…]` (spec 10.5, decision
//! 0211): the program runs in native code, while a thread watches its
//! files, compiles each change and has the JIT swap it in
//! (`kavach_pipeline::run_hot`). A native program's thread can't be
//! stopped from outside, so a change that can't be swapped in starts the
//! program again as a new process: on Unix in place of this one (`exec`),
//! keeping its process id; on Windows as a child of this process, which
//! starts a new child each time one ends saying why in a file.

use crate::watched::{Looker, home};
use kavach_driver::Compiled;
use kavach_driver::hot_changes::{shape, what_changed};
use kavach_kir::Program;
use kavach_pipeline::Change;
use std::path::{Path, PathBuf};
use std::process::{Command, ExitCode};
use std::sync::mpsc;
use std::time::Duration;

/// The variable that makes `kavach run --native` run hot, naming the file
/// it says why it must run again in (on Windows).
const AGAIN: &str = "KAVACH_HOT_AGAIN";

/// `kavach run --hot --native path [args…]`: `kavach run --native` with
/// `AGAIN` set, and no inlining between functions, so a changed function
/// never stays inside a caller that didn't change.
pub(crate) fn hot_native(path: &str, rest: &[&str]) -> ExitCode {
    let Ok(me) = std::env::current_exe() else {
        return ExitCode::from(2);
    };
    let why = std::env::temp_dir().join(format!("kavach-hot-{}.txt", std::process::id()));
    let passes = match std::env::var("KAVACH_PASSES") {
        Ok(p) => format!("{p},-inline"),
        Err(_) => "-inline".to_string(),
    };
    let mut command = Command::new(&me);
    command.args(["run", "--native", path]).args(rest);
    command.env(AGAIN, &why).env("KAVACH_PASSES", &passes);
    run_hot(command, &why)
}

/// Becomes the program running hot (`exec`), keeping this process's id.
#[cfg(unix)]
fn run_hot(mut command: Command, _why: &Path) -> ExitCode {
    use std::os::unix::process::CommandExt;
    let e = command.exec();
    eprintln!("error: {e}");
    ExitCode::from(2)
}

/// Runs the program hot as a child, and again each time it ends saying
/// why in `why`.
#[cfg(not(unix))]
fn run_hot(mut command: Command, why: &Path) -> ExitCode {
    let held = crate::watch::hold();
    if let Some((_, path)) = &held {
        command.env(crate::watch::HELD, path);
    }
    loop {
        let _ = std::fs::remove_file(why);
        let status = command.status();
        match std::fs::read_to_string(why) {
            Ok(said) => eprintln!("-- running again: {said}"),
            Err(_) => {
                let code = status.ok().and_then(|s| s.code()).unwrap_or(1);
                return ExitCode::from(u8::try_from(code).unwrap_or(1));
            }
        }
    }
}

/// When this process runs hot: the file it says why it must run again in.
pub(crate) fn child() -> Option<PathBuf> {
    std::env::var_os(AGAIN).map(PathBuf::from)
}

/// Runs the program again from its start, saying why: in place of this
/// process.
#[cfg(unix)]
fn again(_file: &Path, why: &str) -> ! {
    use std::os::unix::process::CommandExt;
    kavach_runtime_native::rt::flush();
    eprintln!("-- running again: {why}");
    let args: Vec<_> = std::env::args_os().skip(1).collect();
    if let Ok(me) = std::env::current_exe() {
        let e = Command::new(me).args(args).exec();
        eprintln!("error: {e}");
    }
    std::process::exit(2)
}

/// Runs the program again from its start, saying why: this child ends,
/// and the process that started it starts another.
#[cfg(not(unix))]
fn again(file: &Path, why: &str) -> ! {
    kavach_runtime_native::rt::flush();
    let _ = std::fs::write(file, why);
    std::process::exit(0)
}

/// The C functions and variables of packages that `program` uses: a new
/// version may use only those the first one loaded.
type CNeeds = (Vec<String>, Vec<String>);

/// In the child: runs `program`, checked as `compiled` from `path`, and
/// swaps in each change while it runs. `c_needs` gives what C a version
/// uses.
pub(crate) fn run(
    path: &str,
    compiled: Compiled,
    program: Program,
    args: &[String],
    c_needs: fn(&Program) -> CNeeds,
    file: PathBuf,
) -> ExitCode {
    kavach_runtime_core::reads::start(None);
    let compiled: &'static Compiled = Box::leak(Box::new(compiled));
    kavach_pipeline::give_shaders(compiled, false);
    let (changes, given) = mpsc::channel();
    let (source, first_c) = (path.to_string(), c_needs(&program));
    std::thread::spawn(move || watch(&source, compiled, first_c, c_needs, &changes, &file));
    match kavach_pipeline::run_hot(&program, args, given) {
        Ok(code) => ExitCode::from(u8::try_from(code).unwrap_or(1)),
        Err(e) => {
            eprintln!("error: native code generation failed: {e}");
            ExitCode::from(3)
        }
    }
}

/// Watches the program's files, and gives each change that checks to the
/// program running hot; or ends the child, saying why, to run it again.
fn watch(
    path: &str,
    mut old: &'static Compiled,
    first_c: CNeeds,
    c_needs: fn(&Program) -> CNeeds,
    changes: &mpsc::Sender<Change>,
    file: &Path,
) {
    let mut build = crate::watch::folders(&[path.to_string()]);
    build.extend(old.embedded_files.iter().cloned());
    let mut looker = Looker::new(home(Some(path)), build, None);
    loop {
        std::thread::sleep(Duration::from_millis(300));
        let Some(seen) = looker.poll() else {
            continue;
        };
        let names = seen.shown();
        if seen.read {
            again(file, &format!("{names} changed"));
        }
        let kept = || eprintln!("-- {names} changed and has errors: the program goes on as it was");
        let Ok(new) = crate::load(path) else {
            kept();
            continue;
        };
        if shape(old) != shape(&new) {
            again(file, &format!("{names} {}", what_changed(old, &new)));
        }
        if old.embedded != new.embedded {
            again(file, &format!("{names} changed"));
        }
        let Ok(program) = kavach_pipeline::lower(&new, &[]) else {
            kept();
            continue;
        };
        let needs = c_needs(&program);
        let more = |have: &[String], want: &[String]| want.iter().any(|n| !have.contains(n));
        if more(&first_c.0, &needs.0) || more(&first_c.1, &needs.1) {
            again(file, &format!("{names} uses C it didn't use before"));
        }
        let (answer, said) = mpsc::channel();
        if changes.send(Change { program, answer }).is_err() {
            return;
        }
        match said.recv() {
            Ok(Ok(())) => {}
            Ok(Err(why)) => again(file, &format!("{names} {why}")),
            Err(_) => return,
        }
        let new: &'static Compiled = Box::leak(Box::new(new));
        // A changed `gpu fn` rebuilds the pipelines that use it.
        kavach_pipeline::give_shaders(new, false);
        eprintln!("-- functions swapped: {names} changed");
        old = new;
    }
}
