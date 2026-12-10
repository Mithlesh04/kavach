// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! `std.app` (spec 14.30): a program's folders follow the system's rule
//! and are made, and a panic writes a crash report naming the functions
//! that were running. The program runs with
//! every folder variable pointing into a folder of its own in the
//! system's temporary folder, so nothing is made in the real ones. The
//! machine's zone and the person's languages and region follow the
//! variables the test gives the program (spec 14.4, 14.30). Keeping the
//! screen awake is a real request, so its test runs only by hand.
//! `app.open` reaches a fake opener, and only on Linux and macOS. A
//! notification is shown for real only by hand, on Windows. The secret
//! store is called only with names it refuses before any store is
//! asked. A tray icon is shown for real only by hand, on Windows.

use std::path::Path;
use std::process::Command;

const PROGRAM: &str = "use std.app
use std.fs

fn fall(n: Int) -> Int {
    if n == 0 {
        panic(\"boom\")
    }
    const below = fall(n - 1)
    below * below + n
}

fn main() ! Error uses Fs {
    const data = try app.data_dir(\"Skyfall\")
    const cache = try app.cache_dir(\"Skyfall\")
    print(`{fs.exists(data)} {fs.exists(cache)}`)
    print(data.ends_with(\"Skyfall\"))
    const bad = app.config_dir(\"a/b\") catch _ => \"refused\"
    print(bad)
    try app.crash_reports(\"crashes\")
    print(fall(40))
}
";

/// How the program runs: in the interpreter, `run --native`, or built.
#[derive(Clone, Copy, Debug)]
enum Mode {
    Interpreted,
    Native,
    Built,
}

fn run_in(dir: &Path, mode: Mode) -> (String, String) {
    let base = dir.join("home");
    let kavach = env!("CARGO_BIN_EXE_kavach");
    let mut cmd = Command::new(kavach);
    match mode {
        Mode::Interpreted => {
            cmd.args(["run", "main.kav"]);
        }
        Mode::Native => {
            cmd.args(["run", "--native", "main.kav"]);
        }
        Mode::Built => {
            let built = Command::new(kavach)
                .args(["build", "main.kav"])
                .current_dir(dir)
                .output()
                .unwrap();
            assert!(
                built.status.success(),
                "{}",
                String::from_utf8_lossy(&built.stderr)
            );
            cmd = Command::new(dir.join(if cfg!(windows) { "main.exe" } else { "main" }));
        }
    }
    for v in [
        "APPDATA",
        "LOCALAPPDATA",
        "HOME",
        "XDG_DATA_HOME",
        "XDG_CONFIG_HOME",
        "XDG_CACHE_HOME",
    ] {
        cmd.env(v, base.join(v.to_lowercase()));
    }
    let out = cmd.current_dir(dir).output().unwrap();
    let text = |b: &[u8]| String::from_utf8_lossy(b).to_string();
    (text(&out.stdout), text(&out.stderr))
}

#[test]
fn folders_are_made_and_a_panic_writes_a_report() {
    for mode in [Mode::Interpreted, Mode::Native, Mode::Built] {
        let dir = std::path::Path::new(env!("CARGO_TARGET_TMPDIR"))
            .join(format!("kavach-app-{mode:?}-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        std::fs::write(dir.join("main.kav"), PROGRAM).unwrap();
        let (out, err) = run_in(&dir, mode);
        let reports: Vec<String> = std::fs::read_dir(dir.join("crashes"))
            .map(|r| {
                r.flatten()
                    .map(|f| std::fs::read_to_string(f.path()).unwrap_or_default())
                    .collect()
            })
            .unwrap_or_default();
        let _ = std::fs::remove_dir_all(&dir);
        assert_eq!(out, "true true\ntrue\nrefused\n", "{mode:?}: {err}");
        assert!(err.contains("panic: boom"), "{err}");
        assert_eq!(reports.len(), 1, "one report: {reports:?}");
        assert!(
            reports[0].starts_with("panic: boom") && reports[0].contains("kavach: "),
            "{}",
            reports[0]
        );
        // The program by its main file, in every mode (spec 14.30): not
        // `kavach`, nor the executable's path.
        assert!(
            reports[0].contains("\nprogram: main\n"),
            "{mode:?}: {}",
            reports[0]
        );
        // The functions running, innermost first (spec 14.30): `fall`
        // uses what it calls itself for twice, so no compiler turns it
        // into a loop, and 40 calls deep, more than LLVM inlines (a
        // function inlined into its caller isn't listed).
        let calls: Vec<&str> = reports[0]
            .lines()
            .filter(|l| l.starts_with("  in "))
            .collect();
        assert_eq!(
            calls.first(),
            Some(&"  in fall (main.kav:4)"),
            "{mode:?}: {}",
            reports[0]
        );
        assert_eq!(
            calls.last(),
            Some(&"  in main (main.kav:12)"),
            "{mode:?}: {}",
            reports[0]
        );
    }
}

/// Environment variables a program is given, by name.
type Vars = &'static [(&'static str, &'static str)];

/// Prints the machine's zone, the person's languages and their region.
const LOCALE: &str = "use std.app
use std.time

fn main() {
    print(time.local_zone().name)
    print(app.languages().join(\",\"))
    print(app.region())
}
";

/// `time.local_zone()` follows `TZ`, and `app.languages()` and `region()`
/// the locale variables (spec 14.4, 14.30), set here for the program
/// alone, in every mode: the machine's own settings are never changed.
/// Windows reads its languages and region from the system, not the
/// variables: there the test checks the zone, and only the form of the
/// rest, which it never prints.
#[test]
fn the_zone_languages_and_region_follow_the_variables() {
    let dir = Path::new(env!("CARGO_TARGET_TMPDIR"))
        .join(format!("kavach-locale-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    std::fs::write(dir.join("main.kav"), LOCALE).unwrap();
    let kavach = env!("CARGO_BIN_EXE_kavach");
    let built = Command::new(kavach)
        .args(["build", "main.kav"])
        .current_dir(&dir)
        .output()
        .unwrap();
    let why = String::from_utf8_lossy(&built.stderr).to_string();
    assert!(built.status.success(), "{why}");
    let exe = dir.join(if cfg!(windows) { "main.exe" } else { "main" });
    let berlin: Vars = &[
        ("TZ", ":Europe/Berlin"),
        ("LANGUAGE", "de_DE:en"),
        ("LANG", "de_DE.UTF-8"),
        ("LC_TIME", "fr_CH.UTF-8"),
    ];
    let cases: [(Vars, [&str; 3]); 3] = [
        (
            &[("TZ", "Europe/Lisbon"), ("LANG", "pt_PT.UTF-8")],
            ["Europe/Lisbon", "pt-PT", "PT"],
        ),
        (berlin, ["Europe/Berlin", "de-DE,en", "CH"]),
        (&[("TZ", "UTC"), ("LC_ALL", "C.UTF-8")], ["UTC", "", ""]),
    ];
    for (vars, want) in cases {
        for how in ["run", "run --native", "build"] {
            let mut cmd = match how {
                "build" => Command::new(&exe),
                _ => {
                    let mut c = Command::new(kavach);
                    c.args(how.split(' ')).arg("main.kav");
                    c
                }
            };
            for v in ["TZ", "LANGUAGE", "LC_ALL", "LC_MESSAGES", "LC_TIME", "LANG"] {
                cmd.env_remove(v);
            }
            let out = cmd
                .envs(vars.iter().copied())
                .current_dir(&dir)
                .output()
                .unwrap();
            let text = String::from_utf8_lossy(&out.stdout).to_string();
            let err = String::from_utf8_lossy(&out.stderr).to_string();
            let lines: Vec<&str> = text.lines().collect();
            if cfg!(windows) {
                // The person's own settings are only checked for their
                // form, never printed.
                assert_eq!(lines.len(), 3, "{how} {vars:?}: {err}");
                assert_eq!(lines[0], want[0], "{how} {vars:?}: {err}");
                let tag = |t: &str| {
                    !t.is_empty() && t.chars().all(|c| c.is_ascii_alphanumeric() || c == '-')
                };
                assert!(
                    lines[1].is_empty() || lines[1].split(',').all(tag),
                    "{how}: languages not tags"
                );
                assert!(
                    matches!(lines[2].len(), 0 | 2 | 3),
                    "{how}: region not a region"
                );
            } else {
                assert_eq!(lines, want, "{how} {vars:?}: {err}");
            }
        }
    }
    let _ = std::fs::remove_dir_all(&dir);
}

/// Keeps the screen awake for a moment, then lets it go (spec 14.30).
const AWAKE: &str = "use std.app
use std.time

fn main() {
    app.keep_awake(true)
    app.keep_awake(true)
    time.sleep_ms(300)
    app.keep_awake(false)
    print(\"done\")
}
";

/// `app.keep_awake` makes a real request and lets it go (spec 14.30), in
/// every mode, and the program ends as usual. It keeps this machine's
/// screen lit for a moment, so it runs only by hand, with a person at the
/// machine: `cargo test -p kavach-cli --test app -- --ignored keep_awake`.
/// No setting is changed, and the request ends with the program.
#[test]
#[ignore = "keeps this machine's screen awake for a moment: run by hand"]
fn keep_awake_makes_a_request_and_lets_it_go() {
    for mode in [Mode::Interpreted, Mode::Native, Mode::Built] {
        let dir = Path::new(env!("CARGO_TARGET_TMPDIR"))
            .join(format!("kavach-awake-{mode:?}-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        std::fs::write(dir.join("main.kav"), AWAKE).unwrap();
        let (out, err) = run_in(&dir, mode);
        let _ = std::fs::remove_dir_all(&dir);
        assert_eq!(out, "done\n", "{mode:?}: {err}");
    }
}

/// Opens a link and a path whose name starts with `-` in `main`, and a
/// link in a `test` block.
#[cfg(unix)]
const OPEN: &str = "use std.app

fn main() ! Error uses Process {
    try app.open(\"https://example.com/a b?q=1&r=2\")
    try app.open(\"-notes.txt\")
}

test \"a link opens nothing under test\" uses Process {
    app.open(\"https://example.com/test\") catch e => panic(`{e}`)
}
";

/// `app.open` hands a link, or a path made full, to the system's opener,
/// and under `kavach test` to nothing (spec 14.30). A fake `xdg-open`,
/// and a fake `open` for macOS, first on `PATH`, write what they were
/// given into a file, so nothing real opens. Not on Windows, whose shell
/// would open a real browser: there only the check of the targets is
/// tested (`runtime/process/src/open.rs`).
#[cfg(unix)]
#[test]
fn open_hands_targets_to_the_opener_and_tests_open_nothing() {
    use std::os::unix::fs::PermissionsExt;
    use std::time::{Duration, Instant};
    let dir =
        Path::new(env!("CARGO_TARGET_TMPDIR")).join(format!("kavach-open-{}", std::process::id()));
    let bin = dir.join("bin");
    std::fs::create_dir_all(&bin).unwrap();
    for name in ["xdg-open", "open"] {
        let fake = bin.join(name);
        let script = "#!/bin/sh\nprintf '%s\\n' \"$@\" >> \"$KAVACH_T_OPENED\"\n";
        std::fs::write(&fake, script).unwrap();
        std::fs::set_permissions(&fake, std::fs::Permissions::from_mode(0o755)).unwrap();
    }
    std::fs::write(dir.join("main.kav"), OPEN).unwrap();
    // The fakes first; the rest stays, for the linker `--native` needs.
    let mut dirs = vec![bin.clone()];
    dirs.extend(std::env::split_paths(
        &std::env::var_os("PATH").unwrap_or_default(),
    ));
    let path = std::env::join_paths(dirs).unwrap();
    let opened = dir.join("opened.txt");
    let kavach = env!("CARGO_BIN_EXE_kavach");
    for how in ["run", "run --native", "test"] {
        let _ = std::fs::remove_file(&opened);
        let out = Command::new(kavach)
            .args(how.split(' '))
            .arg("main.kav")
            .env("PATH", &path)
            .env("KAVACH_T_OPENED", &opened)
            .current_dir(&dir)
            .output()
            .unwrap();
        let err = String::from_utf8_lossy(&out.stderr).to_string();
        assert!(out.status.success(), "{how}: {err}");
        // The openers run on after the program, so their lines come late.
        let until = Instant::now() + Duration::from_secs(if how == "test" { 2 } else { 20 });
        let mut lines: Vec<String> = Vec::new();
        while Instant::now() < until && lines.len() < 2 {
            std::thread::sleep(Duration::from_millis(50));
            let text = std::fs::read_to_string(&opened).unwrap_or_default();
            lines = text.lines().map(str::to_string).collect();
        }
        if how == "test" {
            assert!(lines.is_empty(), "a test opened {lines:?}");
            continue;
        }
        lines.sort();
        assert_eq!(lines.len(), 2, "{how}: {lines:?} {err}");
        assert!(lines[0].starts_with('/'), "{how}: {lines:?}");
        assert!(lines[0].ends_with("/-notes.txt"), "{how}: {lines:?}");
        assert_eq!(lines[1], "https://example.com/a b?q=1&r=2", "{how}");
    }
    let _ = std::fs::remove_dir_all(&dir);
}

/// Shows a notification in `main`, and one in a `test` block.
const NOTIFY: &str = "use std.app

fn main() uses Window, Console {
    app.notify(\"Export done\", \"Saved <a & b>.csv\") catch e => print(`{e}`)
    print(\"done\")
}

test \"a notification shows nothing under test\" uses Window {
    app.notify(\"Export done\", \"Saved\") catch e => panic(`{e}`)
}
";

/// Writes `NOTIFY` into a folder of its own for `how`.
fn notify_dir(how: &str) -> std::path::PathBuf {
    let dir = Path::new(env!("CARGO_TARGET_TMPDIR"))
        .join(format!("kavach-notify-{how}-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    std::fs::write(dir.join("main.kav"), NOTIFY).unwrap();
    dir
}

/// `app.notify` fails with `Unavailable` where notifications aren't built
/// yet, in every mode, and under `kavach test` shows nothing and
/// succeeds (spec 14.30). Not on Windows, where a real toast would show.
#[cfg(not(windows))]
#[test]
fn notify_says_it_is_unbuilt_and_tests_show_nothing() {
    let want = "Unavailable(reason: \"notifications aren't built on this system yet\")\ndone\n";
    for mode in [Mode::Interpreted, Mode::Native, Mode::Built] {
        let dir = notify_dir(&format!("{mode:?}"));
        let (out, err) = run_in(&dir, mode);
        let _ = std::fs::remove_dir_all(&dir);
        assert_eq!(out, want, "{mode:?}: {err}");
    }
    let dir = notify_dir("test");
    let out = Command::new(env!("CARGO_BIN_EXE_kavach"))
        .args(["test", "main.kav"])
        .current_dir(&dir)
        .output()
        .unwrap();
    let _ = std::fs::remove_dir_all(&dir);
    let err = String::from_utf8_lossy(&out.stderr);
    assert!(out.status.success(), "{err}");
}

/// `app.notify` shows one real toast in each mode (spec 14.30), titled
/// "Export done", with the text `Saved <a & b>.csv` as written. Run by
/// hand on Windows, with a person to see the three toasts:
/// `cargo test -p kavach-cli --test app -- --ignored notify_shows`.
#[cfg(windows)]
#[test]
#[ignore = "shows three real notifications: run by hand"]
fn notify_shows_a_toast_in_every_mode() {
    for mode in [Mode::Interpreted, Mode::Native, Mode::Built] {
        let dir = notify_dir(&format!("{mode:?}"));
        let (out, err) = run_in(&dir, mode);
        let _ = std::fs::remove_dir_all(&dir);
        assert_eq!(out, "done\n", "{mode:?}: {err}");
    }
}

/// Calls the secret store only with what it refuses before any store is
/// asked, so it reaches no real one on any system (spec 14.30).
const SECRETS: &str = "use std.app

fn main() uses Keychain {
    app.secret_set(\"Sky/fall\", \"token\", \"t\") catch e => print(e)
    const got = app.secret_get(\"\", \"token\") catch e => {
        print(e)
        none
    }
    print(reveal(got) ?? \"(none)\")
    app.secret_remove(\"Skyfall\", \"\") catch e => print(e)
}
";

/// The secret store's calls reach the runtime and come back as
/// `AppError`, in the interpreter and native code alike. Only refused
/// names are used: the machine's store is never read or changed.
#[test]
fn refused_secret_names_fail_in_every_mode() {
    for mode in [Mode::Interpreted, Mode::Native] {
        let dir = Path::new(env!("CARGO_TARGET_TMPDIR"))
            .join(format!("kavach-secrets-{mode:?}-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        std::fs::write(dir.join("main.kav"), SECRETS).unwrap();
        let (out, err) = run_in(&dir, mode);
        let _ = std::fs::remove_dir_all(&dir);
        let lines: Vec<&str> = out.lines().collect();
        assert_eq!(lines.len(), 4, "{mode:?}: {out}{err}");
        assert!(lines[0].contains("can't hold `/`"), "{mode:?}: {out}");
        assert!(lines[1].contains("neither empty"), "{mode:?}: {out}");
        assert_eq!(lines[2], "(none)", "{mode:?}");
        assert!(lines[3].contains("neither empty"), "{mode:?}: {out}");
        assert!(
            lines.iter().take(2).all(|l| l.starts_with("Unavailable(")),
            "{out}"
        );
    }
}

/// Shows a red square in the tray and prints each click on it; a right
/// click ends it (spec 14.30).
const TRAY: &str = "use std.app
use std.image

fn main() uses Window, Console {
    const red = Image(width: 1, height: 1, pixels: [255, 0, 0, 255])
    const tray = app.tray(red, \"Kavach: right-click to end\") catch e => {
        print(e)
        return
    }
    const (send, clicks) = Channel<TrayEvent>(capacity: 4)
    spawn tray.events(send)
    for c in clicks {
        print(c)
        if c == TrayEvent.RightClicked {
            return
        }
    }
}
";

/// `app.tray` fails with `Unavailable` where tray icons aren't built
/// yet, in the interpreter and native code (spec 14.30). On Windows a
/// real icon shows, so there it runs by hand, with a person to click:
/// `cargo test -p kavach-cli --test app -- --ignored tray`.
#[test]
#[cfg_attr(windows, ignore = "shows a real tray icon: run by hand")]
fn tray_icons_show_or_say_they_are_unbuilt() {
    for mode in [Mode::Interpreted, Mode::Native] {
        let dir = Path::new(env!("CARGO_TARGET_TMPDIR"))
            .join(format!("kavach-tray-{mode:?}-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        std::fs::write(dir.join("main.kav"), TRAY).unwrap();
        let (out, err) = run_in(&dir, mode);
        let _ = std::fs::remove_dir_all(&dir);
        let want = match cfg!(windows) {
            true => out
                .lines()
                .last()
                .is_some_and(|l| l.ends_with("RightClicked")),
            false => out == "Unavailable(reason: \"tray icons aren't built on this system yet\")\n",
        };
        assert!(want, "{mode:?}: {out}{err}");
    }
}
