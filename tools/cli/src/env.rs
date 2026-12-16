// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! `.env` files and single variables for `kavach run`, `test` and
//! `build` (spec 10.13, decision 0084): `--env-file <path>`, `--env
//! NAME=value`, `--no-env-file` and `[env]` in `kavach.toml`.

use kavach_runtime_core::env_file;
use std::path::{Path, PathBuf};
use std::sync::Mutex;

#[derive(Default)]
pub(crate) struct Flags {
    file: Option<String>,
    vars: Vec<(String, String)>,
    none: bool,
}

/// What `kavach build` writes beside the executable, worked out first:
/// the `.env` file and its text as it is, and the values written after it.
type ForBuild = (Option<(PathBuf, String)>, Vec<(String, String)>);
static FOR_BUILD: Mutex<Option<ForBuild>> = Mutex::new(None);

/// Takes `--env-file <path>`, `--env NAME=value` and `--no-env-file`
/// from among Kavach's own flags, before the file (spec 10.5): one behind
/// it is the program's argument.
pub(crate) fn take_flags(mut args: Vec<String>) -> Result<(Vec<String>, Flags), String> {
    let mut flags = Flags::default();
    if !matches!(
        args.first().map(String::as_str),
        Some("run" | "test" | "build")
    ) {
        return Ok((args, flags));
    }
    let mut i = 1;
    while i < args.len() && args[i].starts_with("--") && args[i] != "--" {
        match args[i].as_str() {
            "--no-env-file" => {
                flags.none = true;
                args.remove(i);
            }
            "--env-file" | "--env" if i + 1 < args.len() => {
                let value = args.remove(i + 1);
                if args.remove(i) == "--env-file" {
                    flags.file = Some(value);
                } else {
                    let Some((name, v)) =
                        value.split_once('=').filter(|(n, _)| env_file::is_name(n))
                    else {
                        return Err(format!(
                            "`--env {value}`: write `--env NAME=value`, with a name of letters, digits and `_`"
                        ));
                    };
                    flags.vars.push((name.to_string(), v.to_string()));
                }
            }
            "--env-file" | "--env" => return Err(format!("`{}` needs a value", args[i])),
            _ => i += 1,
        }
    }
    Ok((args, flags))
}

/// `args` for a workspace's member, whose command runs in its own folder:
/// the file `--env-file` names is from `here`.
pub(crate) fn for_member(args: &[String], here: &Path) -> Vec<String> {
    let mut out: Vec<String> = args.to_vec();
    if let Some(i) = args.iter().position(|a| a == "--env-file")
        && let Some(file) = out.get_mut(i + 1)
    {
        *file = here.join(&*file).to_string_lossy().to_string();
    }
    out
}

/// The `.env` file for the program at `path` and its text, when there is
/// one; and `[env.vars]`, which override it.
type Sources = (Option<(PathBuf, String)>, Vec<(String, String)>);

fn sources(flags: &Flags, path: &str) -> Result<Sources, String> {
    let full = std::fs::canonicalize(path).unwrap_or_else(|_| PathBuf::from(path));
    let root = full
        .ancestors()
        .find(|d| d.join("kavach.toml").is_file())
        .map(Path::to_path_buf);
    let config = match &root {
        Some(_) => kavach_driver::Config::for_file(Path::new(path))?.env,
        None => Default::default(),
    };
    let named = flags
        .file
        .as_ref()
        .map(PathBuf::from)
        .or_else(|| Some(root.as_ref()?.join(config.file.as_ref()?)));
    let file = match (&named, &root) {
        _ if flags.none => None,
        (Some(f), _) => Some(f.clone()),
        (None, Some(r)) => Some(r.join(".env")).filter(|f| f.is_file()),
        (None, None) => None,
    };
    let text = match file {
        Some(f) => {
            let text = env_file::read(&f, &kavach_driver::relative_path(&f))?;
            Some((f, text))
        }
        None => None,
    };
    Ok((text, config.vars_as_text()?))
}

/// Before `command` runs the program at `path`: for `run` and `test`, the
/// values the program sees and its own folder; for `build`, what goes beside it. A wrong
/// line in the file is the program's error at its first `env` call, so
/// `build` copies the file as it is (spec 10.13).
pub(crate) fn prepare(command: &str, flags: Flags, path: &str) -> Result<(), String> {
    // The program's own folder under `run` and `test`: its package's
    // root (spec 14.30).
    if command != "build" {
        let root = kavach_driver::root_of(Path::new(path));
        kavach_runtime_core::app::set_program_folder(root);
    }
    let (file, vars) = sources(&flags, path)?;
    if command == "build" {
        // `--no-env-file` builds without one at all.
        let after: Vec<_> = vars.into_iter().chain(flags.vars).collect();
        if let Ok(mut b) = FOR_BUILD.lock() {
            *b = (!flags.none).then_some((file, after));
        }
        return Ok(());
    }
    // A lone file's `.env` is not read: `env` says so when it would help.
    let beside = kavach_driver::root_of(Path::new(path)).join(".env");
    let unread = (file.is_none() && !flags.none && command == "run" && beside.is_file())
        .then(|| (kavach_driver::relative_path(&beside), path.to_string()));
    let (mut defaults, wrong) =
        match file.map(|(f, text)| env_file::parse(&text, &kavach_driver::relative_path(&f))) {
            Some(Err(why)) => (Vec::new(), Some(why)),
            Some(Ok(read)) => (read, None),
            None => (Vec::new(), None),
        };
    env_file::set_wrong(wrong);
    env_file::set_unread(unread);
    defaults.extend(vars);
    env_file::set(flags.vars, defaults);
    Ok(())
}

/// After `kavach build` wrote `out`: its `.env` beside it, or none. A
/// `.env` there that `kavach build` wrote before is removed when there is
/// nothing to write; any other is left alone. A copy that can't be
/// removed fails the build: the program would read its old values. So does
/// anything else there (`ours`), unless it is the file to copy.
pub(crate) fn write_beside(out: &Path) -> Result<(), String> {
    let wanted = FOR_BUILD.lock().ok().and_then(|v| v.clone());
    let beside = out.with_file_name(".env");
    let ours = ours(&beside);
    let has_text =
        |f: &Option<(PathBuf, String)>| f.as_ref().is_some_and(|f| !f.1.trim().is_empty());
    let Some((file, vars)) = wanted.filter(|(f, v)| has_text(f) || !v.is_empty()) else {
        if ours == Some(true) {
            std::fs::remove_file(&beside)
                .map_err(|e| format!("can't remove {}: {e}", beside.display()))?;
        }
        return Ok(());
    };
    if ours == Some(false) {
        let real = |f: &Path| std::fs::canonicalize(f).ok();
        let same =
            (file.as_ref()).is_some_and(|(f, _)| real(f).is_some_and(|f| real(&beside) == Some(f)));
        if same && vars.is_empty() {
            return Ok(()); // the program reads that one
        }
        return Err(format!(
            "{} isn't one `kavach build` wrote, so the program's values don't replace it: build into another folder with `-o`, or leave them out with `--no-env-file` (spec 10.13)",
            kavach_driver::relative_path(&beside)
        ));
    }
    // The file as it is, then the values that beat it: a name given
    // twice keeps its last value.
    let written = env_file::write(&vars);
    let (header, lines) = written.split_once('\n').unwrap_or((&written, ""));
    let file = file.map(|(_, text)| text).unwrap_or_default();
    let file = file.strip_prefix('\u{feff}').unwrap_or(&file);
    let mut text = format!("{header}\n{file}");
    if !text.ends_with('\n') {
        text.push('\n');
    }
    text.push_str(lines);
    std::fs::write(&beside, text).map_err(|e| format!("can't write {}: {e}", beside.display()))?;
    only_owner_reads(&beside);
    eprintln!("wrote {}", kavach_driver::relative_path(&beside));
    Ok(())
}

/// Whether `kavach build` wrote what is at `path`; `None` when nothing is
/// there. Only a file that starts as it writes one is: what can't be read,
/// a folder or a link is a person's.
fn ours(path: &Path) -> Option<bool> {
    let there = match std::fs::symlink_metadata(path) {
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => return None,
        there => there,
    };
    let text = (there.is_ok_and(|m| m.is_file())).then(|| std::fs::read(path));
    Some(matches!(text, Some(Ok(t)) if t.starts_with(b"# Written by `kavach build`")))
}

/// Secrets: on Unix, only the file's owner may read it.
#[cfg(unix)]
fn only_owner_reads(path: &Path) {
    use std::os::unix::fs::PermissionsExt;
    let _ = std::fs::set_permissions(path, std::fs::Permissions::from_mode(0o600));
}

#[cfg(not(unix))]
fn only_owner_reads(_: &Path) {}
