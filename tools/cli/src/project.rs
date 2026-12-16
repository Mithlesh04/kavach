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

/// Every `.kav` file of the project at or above the current folder, and
/// with `members` of its workspace's members, named from the current
/// folder (`fmt` and `fix`, spec 10.5); `None` in no project.
pub(crate) fn files(members: bool) -> Option<Result<Vec<PathBuf>, String>> {
    let root = root()?;
    let here = std::env::current_dir().unwrap_or_default();
    let all = || {
        let mut roots = vec![root.clone()];
        if members {
            roots.extend(kavach_driver::workspace::members(&root)?);
        }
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
        ],
        "check" => &["--format", "json"],
        "audit" => &["--fail-on-unsafe"],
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
pub(crate) fn expand(args: Vec<String>) -> Vec<String> {
    let Some(command) = args.first().map(String::as_str) else {
        return args;
    };
    if !matches!(
        command,
        "run" | "build" | "test" | "check" | "audit" | "proto"
    ) {
        return args;
    }
    // `kavach audit verify <log>` reads a log, not the program (spec 8.6).
    if command == "audit" && args.get(1).is_some_and(|a| a == "verify") {
        return args;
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
        return args;
    }
    let Some(root) = root() else {
        return args;
    };
    // A library has `src/lib.kav` instead (spec 10.3); `check` and `test`
    // take it when there is no `main.kav`.
    let layout = layout(&root);
    let entry = match command {
        _ if lib => &layout.lib,
        "check" | "test" => layout.entry(),
        _ => &layout.main,
    };
    let main = entry.to_string_lossy().to_string();
    // Everything after `--` belongs to the program.
    if let Some(i) = rest.iter().position(|a| a == "--") {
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
    out
}

/// `kavach check`, `test` or `build` with no file at a workspace's root
/// (spec 10.14): the command in each member's folder, in the order
/// `members` lists them, each member's lines headed by its folder. `None`
/// when this isn't such a command.
pub(crate) fn workspace(args: &[String]) -> Option<ExitCode> {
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
            eprintln!("error: {e}");
            return Some(ExitCode::from(1));
        }
    };
    let me = std::env::current_exe().ok()?;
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
        let library = Layout::of(&member).is_ok_and(|l| !l.main.is_file());
        if command == "build" && library {
            say("a library: the packages that use it build it");
            continue;
        }
        let ran = std::process::Command::new(&me)
            .args(args)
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

/// Where `kavach test` saves found cases for `file`: `found/` in its
/// project's tests folder. A file in no project saves none (spec 11.4).
pub(crate) fn found_file(file: &Path) -> Option<PathBuf> {
    let stem = file
        .file_stem()
        .map_or("main".into(), |s| s.to_string_lossy().to_string());
    let root = kavach_driver::Config::for_file(file).ok()?.root?;
    let tests = Layout::of(&root).ok()?.tests;
    Some(tests.join("found").join(format!("{stem}.kavf")))
}

/// The program `path`, checked, to run or build: one with a place to start
/// (spec 10.5). A file that only declares, as one with only `test` blocks,
/// has no `main`.
pub(crate) fn startable(path: &str) -> Result<kavach_driver::Compiled, ExitCode> {
    use kavach_ast::ItemKind;
    let compiled = crate::load(path)?;
    let entry = (compiled.files.get(1)).map_or(u32::MAX, |next| next.start);
    let mut own = (compiled.file.items.iter()).filter(|i| i.span.start < entry);
    let starts = own.clone().any(|i| match &i.kind {
        ItemKind::Fn(f) => f.name.name == "main",
        ItemKind::Stmt(_) => true,
        _ => false,
    });
    if starts || own.next().is_none() {
        return Ok(compiled);
    }
    let tests = (compiled.file.items.iter()).any(|i| matches!(i.kind, ItemKind::Test(_)));
    let help = match tests {
        true => "; `kavach test` runs its tests",
        false => "",
    };
    eprintln!(
        "error: {path} has no `fn main` and no statements, so there is nothing to run{help} (spec 10.5)"
    );
    Err(ExitCode::from(1))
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
    for (path, text) in files {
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
