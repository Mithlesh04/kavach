// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! `.env` files (spec 10.13): `kavach run` reads the project's, `--env`
//! beats the real environment, which beats the file and `[env.vars]`;
//! `kavach build` copies them beside the executable, which reads that
//! copy, or the file `KAVACH_ENV_FILE` names; values are never compiled in.

use std::fs;
use std::path::Path;
use std::process::{Command, Output};

fn run(dir: &Path, program: &str, args: &[&str], vars: &[(&str, &str)]) -> Output {
    Command::new(program)
        .args(args)
        .env_remove("KAVACH_ENV_FILE")
        .env_remove("GREETING")
        .env_remove("PORT")
        .envs(vars.iter().copied())
        .current_dir(dir)
        .output()
        .unwrap()
}

fn kavach(dir: &Path, args: &[&str], vars: &[(&str, &str)]) -> String {
    let out = run(dir, env!("CARGO_BIN_EXE_kavach"), args, vars);
    String::from_utf8_lossy(&out.stdout).into_owned() + &String::from_utf8_lossy(&out.stderr)
}

#[test]
fn programs_read_the_dot_env_file() {
    let dir = std::path::Path::new(env!("CARGO_TARGET_TMPDIR"))
        .join(format!("kavach-env-{}", std::process::id()));
    let _ = fs::remove_dir_all(&dir);
    fs::create_dir_all(dir.join("src")).unwrap();
    fs::write(
        dir.join("kavach.toml"),
        "[package]\nname = \"envapp\"\nversion = \"0.1.0\"\nedition = \"2026\"\n\n[env]\nvars = { MODE = \"from-toml\" }\n",
    )
    .unwrap();
    fs::write(
        dir.join("src/main.kav"),
        "fn main() uses Env, Console {\n    const g = reveal(env(\"GREETING\") catch \"unset\")\n    const p = reveal(env(\"PORT\") catch \"unset\")\n    const m = reveal(env(\"MODE\") catch \"unset\")\n    print(`{g} {p} {m}`)\n}\n",
    )
    .unwrap();
    fs::write(
        dir.join(".env"),
        "# test\nGREETING=\"hi there\"\nPORT=8080\nMODE=from-file\n",
    )
    .unwrap();

    // `kavach run`: the file, `[env.vars]` over it, the real environment
    // over both, and `--env` over everything.
    assert_eq!(kavach(&dir, &["run"], &[]), "hi there 8080 from-toml\n");
    assert_eq!(
        kavach(&dir, &["run"], &[("PORT", "7000")]),
        "hi there 7000 from-toml\n"
    );
    let forced = kavach(&dir, &["run", "--env", "PORT=9000"], &[("PORT", "7000")]);
    assert_eq!(forced, "hi there 9000 from-toml\n");
    assert_eq!(
        kavach(&dir, &["run", "--no-env-file"], &[]),
        "unset unset from-toml\n"
    );
    fs::write(dir.join("test.env"), "GREETING=other\n").unwrap();
    let named = kavach(&dir, &["run", "--env-file", "test.env"], &[]);
    assert_eq!(named, "other unset from-toml\n");

    // `kavach build`: the copy beside the executable holds the values,
    // and the executable holds none of them.
    let built = kavach(&dir, &["build", "--env", "PORT=5000"], &[]);
    assert!(built.contains("wrote"), "{built}");
    let exe = dir
        .join(".kavach/bin")
        .join(format!("envapp{}", std::env::consts::EXE_SUFFIX));
    let bytes = fs::read(&exe).unwrap();
    assert!(
        !bytes.windows(8).any(|w| w == b"hi there"),
        "a value was compiled in"
    );
    let exe = exe.to_string_lossy().to_string();
    let shown = |vars: &[(&str, &str)]| {
        let out = run(&dir, &exe, &[], vars);
        String::from_utf8_lossy(&out.stdout).into_owned() + &String::from_utf8_lossy(&out.stderr)
    };
    assert_eq!(shown(&[]), "hi there 5000 from-toml\n");
    // The place it runs has the last word (`docker run -e PORT=80`).
    assert_eq!(shown(&[("PORT", "80")]), "hi there 80 from-toml\n");
    assert_eq!(
        shown(&[("KAVACH_ENV_FILE", "test.env")]),
        "other unset unset\n"
    );
    fs::write(dir.join("bad.env"), "no equals sign\n").unwrap();
    let bad = run(&dir, &exe, &[], &[("KAVACH_ENV_FILE", "bad.env")]);
    assert_eq!(bad.status.code(), Some(2));
    assert!(String::from_utf8_lossy(&bad.stderr).contains("bad.env:1: expected `NAME=value`"));

    // `--no-env-file` removes the copy an earlier build wrote.
    // The copy goes only when the build itself succeeds, so say why not.
    let rebuilt = kavach(&dir, &["build", "--no-env-file"], &[]);
    assert!(!dir.join(".kavach/bin/.env").exists(), "{rebuilt}");
    assert_eq!(shown(&[]), "unset unset unset\n");

    let _ = fs::remove_dir_all(&dir);
}

/// A `.env` a person wrote is never replaced by a build's (spec 10.13): one
/// beside the executable that is the program's own is read there, and any
/// other stops the build.
#[test]
fn a_build_keeps_a_dot_env_it_did_not_write() {
    let dir = std::path::Path::new(env!("CARGO_TARGET_TMPDIR"))
        .join(format!("kavach-env-kept-{}", std::process::id()));
    let _ = fs::remove_dir_all(&dir);
    fs::create_dir_all(dir.join("src")).unwrap();
    fs::create_dir_all(dir.join("out")).unwrap();
    fs::write(dir.join("kavach.toml"), "[package]\nname = \"envkept\"\n").unwrap();
    let main = "fn main() {\n    print(reveal(env(\"PORT\") catch _ => \"unset\"))\n}\n";
    fs::write(dir.join("src/main.kav"), main).unwrap();
    let own = "# Mine.\nPORT=8080\n";
    fs::write(dir.join(".env"), own).unwrap();
    // `main` beside the project's own `.env`.
    let build = |args: &[&str]| {
        let out = run(&dir, env!("CARGO_BIN_EXE_kavach"), args, &[]);
        let kept = fs::read_to_string(dir.join(".env")).unwrap();
        assert_eq!(kept, own, "{args:?}");
        (
            out.status.success(),
            String::from_utf8_lossy(&out.stderr).into_owned(),
        )
    };
    let (built, said) = build(&["build", "src/main.kav"]);
    assert!(built, "{said}");
    let exe = dir.join(format!("main{}", std::env::consts::EXE_SUFFIX));
    let out = run(&dir, &exe.to_string_lossy(), &[], &[]);
    assert_eq!(String::from_utf8_lossy(&out.stdout), "8080\n");
    let (built, said) = build(&["build", "--env", "PORT=1", "src/main.kav"]);
    assert!(!built, "{said}");
    assert!(
        said.contains(".env isn't one `kavach build` wrote"),
        "{said}"
    );
    fs::write(dir.join("out/.env"), "OTHER=1\n").unwrap();
    let (built, said) = build(&["build", "src/main.kav", "-o", "out/app"]);
    assert!(!built, "{said}");
    let other = fs::read_to_string(dir.join("out/.env")).unwrap();
    assert_eq!(other, "OTHER=1\n");
    let _ = fs::remove_dir_all(&dir);
}

/// `text` as Windows PowerShell 5's `>` writes it.
fn utf16(text: &str) -> Vec<u8> {
    let marked = format!("\u{feff}{text}");
    marked.encode_utf16().flat_map(u16::to_le_bytes).collect()
}

/// A project in a folder of its own, named for `name`, whose program
/// prints `PORT`, which its `.env` sets.
fn port_project(name: &str) -> std::path::PathBuf {
    let dir = std::path::Path::new(env!("CARGO_TARGET_TMPDIR"))
        .join(format!("kavach-env-{name}-{}", std::process::id()));
    let _ = fs::remove_dir_all(&dir);
    fs::create_dir_all(dir.join("src")).unwrap();
    fs::write(dir.join("kavach.toml"), "[package]\nname = \"envport\"\n").unwrap();
    let main = "fn main() {\n    print(reveal(env(\"PORT\") catch _ => \"unset\"))\n}\n";
    fs::write(dir.join("src/main.kav"), main).unwrap();
    fs::write(dir.join(".env"), "PORT=8080\n").unwrap();
    dir
}

/// What is at the place of a build's `.env` and can't be told to be one it
/// wrote is never replaced, and never removed (spec 10.13): text in
/// another encoding, a file that can't be read, a folder and a link.
#[test]
fn a_build_keeps_what_it_cannot_tell_is_its_own() {
    let dir = port_project("keeps");
    let there = |case: &str| dir.join(case).join(".env");
    let ours = "# Written by `kavach build` (spec 10.13): don't commit it.\nPORT=1\n";
    let mut cases = vec!["utf16", "latin1", "folder"];
    for case in ["utf16", "latin1", "folder", "link", "locked"] {
        fs::create_dir_all(dir.join(case)).unwrap();
    }
    fs::write(there("utf16"), utf16("OTHER=1\n")).unwrap();
    fs::write(there("latin1"), b"NAME=caf\xe9\n").unwrap();
    fs::create_dir(there("folder")).unwrap();
    fs::write(there("folder").join("pyvenv.cfg"), "home = /usr\n").unwrap();
    // A link to a file that looks like a build's. Windows asks for a right
    // to make one, so it is left out there without it.
    let target = dir.join("shared.env");
    fs::write(&target, ours).unwrap();
    #[cfg(unix)]
    let linked = std::os::unix::fs::symlink(&target, there("link"));
    #[cfg(windows)]
    let linked = std::os::windows::fs::symlink_file(&target, there("link"));
    if linked.is_ok() {
        cases.push("link");
    }
    // A file that may be written but not read. The superuser reads it all
    // the same, so it is left out for one.
    fs::write(there("locked"), "SECRET=1\n").unwrap();
    may_read(&there("locked"), false);
    if fs::read(there("locked")).is_err() {
        cases.push("locked");
    }
    let bytes = |case: &str| match case {
        "folder" => fs::read(there(case).join("pyvenv.cfg")).unwrap(),
        _ => fs::read(there(case)).unwrap_or_default(),
    };
    let before: Vec<_> = cases.iter().map(|c| bytes(c)).collect();
    for (case, before) in cases.iter().zip(before) {
        let out = format!("{case}/app");
        let build = |flags: &[&str]| {
            let args = [&["build"], flags, &["src/main.kav", "-o", &out]].concat();
            run(&dir, env!("CARGO_BIN_EXE_kavach"), &args, &[])
        };
        let (with, without) = (build(&[]), build(&["--no-env-file"]));
        let said = String::from_utf8_lossy(&with.stderr);
        assert!(!with.status.success(), "{case}: {said}");
        assert!(
            said.contains("isn't one `kavach build` wrote"),
            "{case}: {said}"
        );
        let said = String::from_utf8_lossy(&without.stderr);
        assert!(without.status.success(), "{case}: {said}");
        assert!(fs::symlink_metadata(there(case)).is_ok(), "{case} is gone");
        assert_eq!(bytes(case), before, "{case}");
    }
    may_read(&there("locked"), true);
    assert_eq!(fs::read_to_string(there("locked")).unwrap(), "SECRET=1\n");
    assert_eq!(fs::read_to_string(&target).unwrap(), ours);
    let _ = fs::remove_dir_all(&dir);
}

/// Lets everyone read the file at `path`, or no one; it may be written
/// either way.
fn may_read(path: &Path, may: bool) {
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        let mode = if may { 0o600 } else { 0o200 };
        fs::set_permissions(path, fs::Permissions::from_mode(mode)).unwrap();
    }
    #[cfg(windows)]
    {
        // Everyone, by the number that has no language: read data.
        let rule: &[&str] = match may {
            true => &["/remove:d", "*S-1-1-0"],
            false => &["/deny", "*S-1-1-0:(RD)"],
        };
        let done = Command::new("icacls").arg(path).args(rule).output();
        assert!(done.unwrap().status.success());
    }
}

/// A project's `.env` is UTF-8, with or without a byte order mark; another
/// encoding is an error that says so, never an empty file (spec 10.13).
#[test]
fn a_dot_env_that_is_not_utf8_says_so() {
    let dir = port_project("encoding");
    fs::write(dir.join(".env"), "\u{feff}PORT=8080\n").unwrap();
    assert_eq!(kavach(&dir, &["run"], &[]), "8080\n");
    let built = kavach(&dir, &["build"], &[]);
    let exe = dir.join(format!(
        ".kavach/bin/envport{}",
        std::env::consts::EXE_SUFFIX
    ));
    let exe = exe.to_string_lossy().into_owned();
    let out = run(&dir, &exe, &[], &[]);
    assert_eq!(String::from_utf8_lossy(&out.stdout), "8080\n", "{built}");
    let marked = utf16("PORT=8080\n");
    for text in [&marked[..], &marked[2..], b"PORT=8080 # caf\xe9\n"] {
        fs::write(dir.join(".env"), text).unwrap();
        for command in ["run", "build"] {
            let out = run(&dir, env!("CARGO_BIN_EXE_kavach"), &[command], &[]);
            let said = String::from_utf8_lossy(&out.stderr);
            assert!(!out.status.success(), "{command}: {said}");
            assert!(
                said.contains("a `.env` file is UTF-8 text"),
                "{command}: {said}"
            );
        }
        assert_eq!(fs::read(dir.join(".env")).unwrap(), text);
        // A built program says the same, and ends with exit code 2.
        let out = run(&dir, &exe, &[], &[("KAVACH_ENV_FILE", ".env")]);
        let said = String::from_utf8_lossy(&out.stderr);
        assert_eq!(out.status.code(), Some(2), "{said}");
        assert!(said.contains("a `.env` file is UTF-8 text"), "{said}");
    }
    let _ = fs::remove_dir_all(&dir);
}

/// A lone file reads no `.env`: the error of a variable the one beside it
/// sets says how to read it, and that command does (spec 10.13).
#[test]
fn a_lone_files_dot_env_is_named_in_the_error() {
    let dir = std::env::temp_dir().join(format!("kavach-env-lone-{}", std::process::id()));
    let _ = fs::remove_dir_all(&dir);
    fs::create_dir_all(&dir).unwrap();
    let src = "fn main() uses Env, Console {\n    const port = env(\"PORT\") catch e => {\n        print(e)\n        return\n    }\n    print(reveal(port))\n}\n";
    fs::write(dir.join("app.kav"), src).unwrap();
    let plain = "environment variable `PORT` is not set\n";
    assert_eq!(kavach(&dir, &["run", "app.kav"], &[]), plain);
    // One that doesn't set it would not help.
    fs::write(dir.join(".env"), "HOST=here\n").unwrap();
    assert_eq!(kavach(&dir, &["run", "app.kav"], &[]), plain);
    fs::write(dir.join(".env"), "PORT=8080\n").unwrap();
    for args in [&["run", "app.kav"][..], &["run", "--native", "app.kav"]] {
        let said = kavach(&dir, args, &[]);
        assert!(
            said.contains("`PORT` is not set: `.env` sets it")
                && said.contains("`kavach run --env-file .env app.kav`"),
            "{said}"
        );
        assert!(!said.contains("8080"), "{said}");
    }
    let read = kavach(&dir, &["run", "--env-file", ".env", "app.kav"], &[]);
    assert_eq!(read, "8080\n");
    let _ = fs::remove_dir_all(&dir);
}

#[test]
fn values_in_kavach_toml_become_text() {
    let dir = std::path::Path::new(env!("CARGO_TARGET_TMPDIR"))
        .join(format!("kavach-env-types-{}", std::process::id()));
    let _ = fs::remove_dir_all(&dir);
    fs::create_dir_all(dir.join("src")).unwrap();
    let toml = |vars: &str| {
        let text = format!(
            "[package]\nname = \"types\"\nversion = \"0.1.0\"\nedition = \"2026\"\n\n[env.vars]\n{vars}"
        );
        fs::write(dir.join("kavach.toml"), text).unwrap();
    };
    fs::write(
        dir.join("src/main.kav"),
        "fn main() ! Error uses Env, Console {\n    const port = try Int(reveal(try env(\"PORT\")))\n    const ratio = reveal(try env(\"RATIO\"))\n    const debug = try Bool(reveal(try env(\"DEBUG\")))\n    const when = reveal(try env(\"WHEN\"))\n    const hosts = reveal(try env(\"HOSTS\")).split(\",\")\n    print(`{port + 1} {ratio} {debug} {when} {hosts.len()}`)\n}\n",
    )
    .unwrap();
    toml("PORT = 8080\nRATIO = 1.5\nDEBUG = true\nWHEN = 2026-11-12\nHOSTS = \"a,b,c\"\n");
    assert_eq!(kavach(&dir, &["run"], &[]), "8081 1.5 true 2026-11-12 3\n");

    // A list is refused: an environment variable holds text.
    toml("HOSTS = [\"a\", \"b\"]\n");
    let refused = kavach(&dir, &["run"], &[]);
    assert!(refused.contains("`HOSTS` in `[env.vars]`"), "{refused}");
    assert!(refused.contains("write a list as text"), "{refused}");
    // So is a name that isn't one, here and in `--env`.
    toml("\"MY-KEY\" = \"x\"\n");
    assert!(kavach(&dir, &["run"], &[]).contains("a name is letters"));
    toml("");
    let flag = kavach(&dir, &["run", "--env", "MY-KEY=x"], &[]);
    assert!(flag.contains("write `--env NAME=value`"), "{flag}");

    let _ = fs::remove_dir_all(&dir);
}

/// A wrong line in `.env` is the program's error at its first `env` call,
/// with exit code 2, under `kavach run` as in a built program, which gets
/// the file copied as it is (spec 10.13).
#[test]
fn a_wrong_line_ends_the_program_at_its_first_env_call() {
    let dir = std::path::Path::new(env!("CARGO_TARGET_TMPDIR"))
        .join(format!("kavach-env-wrong-{}", std::process::id()));
    let _ = fs::remove_dir_all(&dir);
    fs::create_dir_all(dir.join("src")).unwrap();
    fs::write(
        dir.join("kavach.toml"),
        "[package]\nname = \"wrong\"\nversion = \"0.1.0\"\n\n[env.vars]\nMODE = \"toml\"\n",
    )
    .unwrap();
    fs::write(
        dir.join("src/main.kav"),
        "fn main() uses Env, Console {\n    print(\"starting\")\n    print(reveal(env(\"PORT\") catch \"unset\"))\n}\n",
    )
    .unwrap();
    fs::write(dir.join(".env"), "GREETING=hi\nPORT 8080\n").unwrap();
    let ends = |out: Output, line: u32| {
        let err = String::from_utf8_lossy(&out.stderr).into_owned();
        assert_eq!(out.status.code(), Some(2), "{err}");
        assert_eq!(String::from_utf8_lossy(&out.stdout), "starting\n");
        assert!(
            err.contains(&format!(".env:{line}: expected `NAME=value`")),
            "{err}"
        );
    };
    let kavach = env!("CARGO_BIN_EXE_kavach");
    ends(run(&dir, kavach, &["run"], &[]), 2);
    ends(
        run(&dir, kavach, &["run", "--native", "src/main.kav"], &[]),
        2,
    );

    let built = run(&dir, kavach, &["build"], &[]);
    assert!(built.status.success(), "{built:?}");
    let copy = fs::read_to_string(dir.join(".kavach/bin/.env")).unwrap();
    assert!(copy.contains("GREETING=hi\nPORT 8080\n"), "{copy}");
    assert!(copy.ends_with("MODE=\"toml\"\n"), "{copy}");
    let exe = dir
        .join(".kavach/bin")
        .join(format!("wrong{}", std::env::consts::EXE_SUFFIX));
    // The copy starts with a line that says `kavach build` wrote it.
    ends(run(&dir, &exe.to_string_lossy(), &[], &[]), 3);
    let _ = fs::remove_dir_all(&dir);
}
