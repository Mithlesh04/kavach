// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! Projects (spec 10.3, 10.5): `kavach new`, and running `run`, `build`,
//! `test` and `check` on a project's main file when no file is given.

use kavach_driver::Layout;
use std::path::{Path, PathBuf};
use std::process::ExitCode;

/// The folder with `kavach.toml` at or above the current folder.
pub(crate) fn root() -> Option<PathBuf> {
    let here = std::env::current_dir().ok()?;
    here.ancestors()
        .find(|d| d.join("kavach.toml").is_file())
        .map(Path::to_path_buf)
}

/// The layout of the project at `root`: the usual one when its `[layout]`
/// is wrong, as the command that then reads `kavach.toml` says why.
pub(crate) fn layout(root: &Path) -> Layout {
    Layout::of(root).unwrap_or_else(|_| Layout::usual(root))
}

/// Every `.kav` file of the project at or above the current folder and of
/// its workspace's members, named from the current folder (`fmt` and
/// `fix`, spec 10.5); `None` in no project.
pub(crate) fn files() -> Option<Result<Vec<PathBuf>, String>> {
    let root = root()?;
    let here = std::env::current_dir().unwrap_or_default();
    let all = || {
        let mut roots = vec![root.clone()];
        roots.extend(kavach_driver::workspace::members(&root)?);
        let mut out = Vec::new();
        for root in roots {
            let files = Layout::of(&root)?.files().into_iter();
            out.extend(files.map(|f| f.strip_prefix(&here).map_or(f.clone(), Path::to_path_buf)));
        }
        Ok(out)
    };
    Some(all())
}

/// The package name from `kavach.toml`, or the folder's name.
fn package_name(root: &Path) -> String {
    let fallback = || {
        root.file_name()
            .map_or("app".into(), |n| n.to_string_lossy().to_string())
    };
    kavach_driver::Config::for_file(&root.join("kavach.toml"))
        .ok()
        .map(|c| c.package.name)
        .filter(|n| !n.is_empty())
        .unwrap_or_else(fallback)
}

/// The flags of `command` that come before the file.
fn own_flags(command: &str) -> &'static [&'static str] {
    match command {
        "run" => &["--native", "--dry-run", "--tracy", "--hot", "--watch-nan"],
        "build" => &[
            "--lib",
            "--bundle",
            "--compress",
            "--compress=max",
            "--tracy",
            "--watch-nan",
            "--release",
            "--debug",
        ],
        "check" => &["--format", "json", "--context"],
        "audit" => &["--fail-on-unsafe", "--panics", "--format", "json"],
        _ => &[],
    }
}

/// Whether `run` or `build` has an option it doesn't take where the file
/// goes (spec 10.5): `kavach run --verbose`, whose `--verbose` is the
/// program's only after `--`.
pub(crate) fn unknown_flag(args: &[String]) -> bool {
    let Some((command, rest)) = args.split_first() else {
        return false;
    };
    let own = own_flags(command);
    let next = rest.iter().find(|a| !own.contains(&a.as_str()));
    matches!(command.as_str(), "run" | "build")
        && next.is_some_and(|a| a.starts_with('-') && a != "--" && a != "--fn" && a != "-o")
}

/// Fills in the project's entry file when a command has no `.kav` file:
/// `kavach run -- a b` becomes `kavach run <root>/src/main.kav a b`, and
/// `kavach build --lib` builds `src/lib.kav` into `.kavach/lib/`.
/// An error, said already, for a project without that file.
pub(crate) fn expand(args: Vec<String>) -> Result<Vec<String>, ExitCode> {
    let Some(command) = args.first().map(String::as_str) else {
        return Ok(args);
    };
    if !matches!(
        command,
        "run" | "build" | "test" | "check" | "audit" | "proto"
    ) {
        return Ok(args);
    }
    // `kavach audit verify <log>` reads a log, not the program (spec 8.6).
    if command == "audit" && args.get(1).is_some_and(|a| a == "verify") {
        return Ok(args);
    }
    let mut rest: Vec<String> = args[1..].to_vec();
    // Kavach's own flags come before the file, and stay there: one moved
    // behind it would be the program's argument, so `--dry-run` would run
    // the program for real (spec 8.5).
    let own = own_flags(command);
    let mut flags = Vec::new();
    while rest.first().is_some_and(|a| own.contains(&a.as_str())) {
        flags.push(rest.remove(0));
    }
    let lib = flags.iter().any(|f| f == "--lib");
    let bundle = flags.iter().any(|f| f == "--bundle");
    if rest.first().is_some_and(|a| a.ends_with(".kav")) {
        return Ok(args);
    }
    let Some(root) = root() else {
        return Ok(args);
    };
    // A library has `src/lib.kav` instead (spec 10.3), which every command
    // but `run` and `build` takes when there is no `main.kav`.
    let layout = layout(&root);
    let entry = match command {
        _ if lib => &layout.lib,
        "run" | "build" => &layout.main,
        _ => layout.entry(),
    };
    if let Some(why) = no_entry(&root, entry) {
        return Err(crate::problem(&why));
    }
    let main = entry.to_string_lossy().to_string();
    // Everything after `--` belongs to the program (`arguments::of`).
    if command != "run"
        && let Some(i) = rest.iter().position(|a| a == "--")
    {
        rest.remove(i);
    }
    let mut out = vec![command.to_string()];
    out.extend(flags);
    out.push(main);
    if lib && !rest.iter().any(|a| a == "-o") {
        let target = root.join(".kavach").join("lib");
        out.extend(["-o".to_string(), target.to_string_lossy().to_string()]);
    } else if command == "build" && !rest.iter().any(|a| a == "-o") && bundle {
        // A bundle goes in a folder of its own (spec 10.17).
        let target = root.join(".kavach").join("bundle");
        out.extend(["-o".to_string(), target.to_string_lossy().to_string()]);
    } else if command == "build" && !rest.iter().any(|a| a == "-o") {
        let exe = format!("{}{}", package_name(&root), std::env::consts::EXE_SUFFIX);
        let target = root.join(".kavach").join("bin").join(exe);
        if let Some(dir) = target.parent() {
            let _ = std::fs::create_dir_all(dir);
        }
        out.extend(["-o".to_string(), target.to_string_lossy().to_string()]);
    }
    out.extend(rest);
    Ok(out)
}

/// Why a command given no file can't work on the project at `root`, whose
/// `entry`, the file it would take, isn't there; `None` when it is, or when
/// a wrong `kavach.toml` is the reason, which the command then gives.
pub(crate) fn no_entry(root: &Path, entry: &Path) -> Option<String> {
    let layout = Layout::of(root).ok()?;
    if entry.is_file() || kavach_driver::Config::for_file(&layout.main).is_err() {
        return None;
    }
    let (main, lib) = (layout.shown(&layout.main), layout.shown(&layout.lib));
    let members = kavach_driver::workspace::members(root).unwrap_or_default();
    Some(if !members.is_empty() && !layout.entry().is_file() {
        let names: Vec<String> = members
            .iter()
            .map(|m| format!("`{}`", layout.shown(m)))
            .collect();
        format!(
            "the workspace's root has no program of its own ({main}): run this in a member's folder, {}; `check`, `test` and `build` at the root run on all of them (spec 10.14)",
            names.join(" or ")
        )
    } else if *entry == layout.lib {
        format!(
            "the project has no {lib}, so it is no library: leave out `--lib` to build its program (spec 10.10)"
        )
    } else if layout.lib.is_file() {
        format!(
            "the project is a library ({lib}), with no {main} to run: `kavach test` runs its tests, and `kavach build --lib` builds it for other languages (spec 10.3)"
        )
    } else {
        format!(
            "the project has no {main}, where a program starts, and no {lib}, a library's root (spec 10.3)"
        )
    })
}

/// `kavach check`, `test` or `build` with no file at a workspace's root
/// (spec 10.14): the command in each member's folder, in the order
/// `members` lists them, each member's lines headed by its folder. `None`
/// when this isn't such a command.
///
/// `given` is the whole command line: `args` is without `--env`.
pub(crate) fn workspace(args: &[String], given: &[String]) -> Option<ExitCode> {
    let command = args.first()?.as_str();
    if !matches!(command, "check" | "test" | "build") || args.iter().any(|a| a.ends_with(".kav")) {
        return None;
    }
    let here = std::env::current_dir().ok()?;
    if !here.join("kavach.toml").is_file() {
        return None;
    }
    let members = match kavach_driver::workspace::members(&here) {
        Ok(m) if !m.is_empty() => m,
        Ok(_) => return None,
        Err(e) => {
            match args.iter().any(|a| a == "json") {
                true => print!("{}", kavach_ai::unchecked_json(&e)),
                false => eprintln!("error: {e}"),
            }
            return Some(ExitCode::from(1));
        }
    };
    let me = std::env::current_exe().ok()?;
    let given = crate::env::for_member(given, &here);
    let wants_library = args.iter().any(|a| a == "--lib");
    let mut failed = false;
    for member in members {
        let shown = member
            .strip_prefix(&here)
            .unwrap_or(&member)
            .to_string_lossy()
            .replace('\\', "/");
        // On the stream the member's report goes to: `test` reports on
        // standard output, `check` and `build` on standard error.
        let say = |line: &str| match command {
            "test" => println!("{line}"),
            _ => eprintln!("{line}"),
        };
        say(&format!("== {shown}"));
        // A wrong `[layout]` is for the command in the member to say.
        let has = |file: fn(&Layout) -> bool| Layout::of(&member).map_or(true, |l| file(&l));
        if command == "build" && wants_library && !has(|l| l.lib.is_file()) {
            say("a program: it has no library to build");
            continue;
        }
        if command == "build" && !wants_library && !has(|l| l.main.is_file()) {
            say("a library: the packages that use it build it");
            continue;
        }
        let ran = std::process::Command::new(&me)
            .args(&given)
            .current_dir(&member)
            .status();
        failed |= !ran.is_ok_and(|s| s.success());
    }
    Some(if failed {
        ExitCode::from(1)
    } else {
        ExitCode::SUCCESS
    })
}

/// The layout of the project the file at `path` is in (spec 10.3), whose
/// `tests/found/` keeps its found cases; `None` in no project.
pub(crate) fn of_file(path: &str) -> Option<Layout> {
    let root = kavach_driver::Config::for_file(Path::new(path))
        .ok()?
        .root?;
    Layout::of(&root).ok()
}

/// The program `path`, checked, to run or build: one with a place to start
/// (spec 10.5). A file that only declares, as one with only `test` blocks
/// or a module of a project, has none.
pub(crate) fn startable(path: &str) -> Result<kavach_driver::Compiled, ExitCode> {
    let compiled = crate::load(path)?;
    match compiled.nothing_to_run(path) {
        None => Ok(compiled),
        Some(why) => Err(crate::problem(&why)),
    }
}

/// `kavach new <name>`.
pub(crate) fn new(name: &str) -> ExitCode {
    let valid = !name.is_empty()
        && name.chars().next().is_some_and(|c| c.is_ascii_lowercase())
        && name
            .chars()
            .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '-')
        && !name.ends_with('-');
    if !valid {
        eprintln!(
            "error: `{name}` is not a valid project name: use lowercase kebab-case, like `my-app`"
        );
        return ExitCode::from(1);
    }
    let root = Path::new(name);
    if root.exists() {
        eprintln!("error: `{name}` already exists");
        return ExitCode::from(1);
    }
    let files = [
        (
            "kavach.toml",
            format!("[package]\nname = \"{name}\"\nversion = \"0.1.0\"\nedition = \"2026\"\n"),
        ),
        (
            "src/main.kav",
            "fn main() {\n    print(\"Hello, world!\")\n}\n".to_string(),
        ),
        (
            ".gitignore",
            "# Build output and caches (spec 10.3).\n.kavach/\n# Fetched dependencies (spec 10.12).\nkavach_modules/\n# Environment variables, often secrets (spec 10.13).\n.env\n# Each agent's state and journal (spec 8.5).\nagents/\n".to_string(),
        ),
    ];
    // The rules for AI tools (spec 13.16).
    let rules = crate::ai_rules::for_new_project();
    for (path, text) in files.into_iter().chain(rules) {
        let path = root.join(path);
        let written = path
            .parent()
            .map_or(Ok(()), std::fs::create_dir_all)
            .and_then(|_| std::fs::write(&path, text));
        if let Err(e) = written {
            eprintln!("error: can't write {}: {e}", path.display());
            return ExitCode::from(1);
        }
    }
    eprintln!("created {name}/\n  cd {name}\n  kavach run");
    ExitCode::SUCCESS
}
