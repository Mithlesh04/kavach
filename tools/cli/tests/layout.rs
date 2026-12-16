// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! A project's own layout (spec 10.3, decision 0305): every command that
//! looks for files works the same in the usual layout and in others, in
//! folders with spaces in their names. `layout_rules.rs` has the rules of
//! `[layout]` itself.

#[path = "common/projects.rs"]
mod projects;

use projects::{Layout, folder, kavach, project, write};
use std::io::{BufRead, BufReader, Write};
use std::path::Path;
use std::process::{Command, Stdio};
use std::sync::mpsc;
use std::time::Duration;

const USUAL: Layout = Layout {
    toml: "",
    source: "src/",
    main: "src/main.kav",
    tests: "tests/",
};

/// The layouts each command is tried in: the usual one, every key set,
/// folders in folders, and the files beside `kavach.toml`.
const LAYOUTS: [Layout; 4] = [
    USUAL,
    Layout {
        toml: "[layout]\nsource = \"the app\"\nmain = \"start.kav\"\ntests = \"my checks\"\n",
        source: "the app/",
        main: "the app/start.kav",
        tests: "my checks/",
    },
    Layout {
        toml: "[layout]\nsource = \"code/kavach/\"\nmain = \"cmd/start.kav\"\n",
        source: "code/kavach/",
        main: "code/kavach/cmd/start.kav",
        tests: "tests/",
    },
    Layout {
        toml: "[layout]\nsource = \".\"\n",
        source: "",
        main: "main.kav",
        tests: "tests/",
    },
];

#[test]
fn a_program_is_checked_run_and_built() {
    for (i, l) in LAYOUTS.iter().enumerate() {
        let dir = project(&format!("run {i}"), l);
        let below = dir.join(l.main).parent().unwrap().to_path_buf();
        for (from, args) in [
            (&dir, &["check"][..]),
            (&dir, &["run"]),
            (&below, &["run"]),
            (&dir, &["run", "--native"]),
            (&dir, &["run", "--dry-run"]),
            (&dir, &["run", l.main]),
        ] {
            let (code, out, err) = kavach(from, args);
            assert_eq!(code, 0, "{l:?} {args:?}: {err}");
            let want = if args[0] == "run" { "30\n" } else { "" };
            assert!(out.ends_with(want), "{l:?} {args:?}: {out}");
            assert!(!err.contains("warning"), "{l:?} {args:?}: {err}");
        }
        let (code, _, err) = kavach(&dir, &["build"]);
        assert_eq!(code, 0, "{l:?}: {err}");
        let exe = format!(".kavach/bin/shop{}", std::env::consts::EXE_SUFFIX);
        let out = Command::new(dir.join(exe)).output().unwrap();
        assert_eq!(String::from_utf8_lossy(&out.stdout), "30\n", "{l:?}");
        // A name the program hasn't: the message names its own folder.
        write(&dir.join(l.main), "use nothing\n\nfn main() {\n}\n");
        let (code, _, err) = kavach(&dir, &["check"]);
        assert_eq!(code, 1, "{err}");
        let at = match l.source {
            "" => "beside `kavach.toml`".to_string(),
            source => format!("in `{source}`"),
        };
        assert!(err.contains(&at), "{l:?}: {err}");
        std::fs::remove_dir_all(&dir).unwrap();
    }
}

/// `kavach test` runs the source folder's tests, `*.test.kav` beside their
/// modules too, and saves what it finds in the tests folder.
#[test]
fn tests_run_and_found_cases_go_to_the_tests_folder() {
    for (i, l) in LAYOUTS.iter().enumerate() {
        let dir = project(&format!("test {i}"), l);
        let (code, out, err) = kavach(&dir, &["test"]);
        assert_eq!(code, 0, "{l:?}: {out}{err}");
        assert!(out.contains("twice the price"), "{l:?}: {out}");
        let fee = "pub fn fee(amount: Int) -> Int {\n    amount + 1\n}\n";
        write(&dir.join(l.source).join("fees.kav"), fee);
        let (code, out, _) = kavach(&dir, &["test", "--seed", "7"]);
        assert_eq!(code, 1, "{l:?}: {out}");
        let found = format!("{}found/fees.kavf", l.tests);
        assert!(dir.join(&found).is_file(), "{l:?}: {out}");
        assert!(out.contains(&format!("saved to {found}")), "{l:?}: {out}");
        std::fs::remove_dir_all(&dir).unwrap();
    }
}

/// `fmt` and `fix` without a path take the source and tests folders, and
/// no package that is in them.
#[test]
fn fmt_and_fix_take_the_projects_files_only() {
    for (i, l) in LAYOUTS.iter().enumerate() {
        let dir = project(&format!("fmt {i}"), l);
        let untidy = "fn spare() -> Int {\n  1\n}\n";
        let ours = [
            format!("{}billing/late.kav", l.source),
            format!("{}story.kav", l.tests),
        ];
        let others = [
            "kavach_modules/far/src/lib.kav".to_string(),
            format!("{}member/src/lib.kav", l.source),
        ];
        write(&dir.join(format!("{}member/kavach.toml", l.source)), "");
        for f in ours.iter().chain(&others) {
            write(&dir.join(f), untidy);
        }
        let (code, _, err) = kavach(&dir, &["fmt", "--check"]);
        let mut named: Vec<&str> = (err.lines())
            .filter_map(|line| line.strip_prefix("not formatted: "))
            .collect();
        named.sort_unstable();
        let mut want = ours.to_vec();
        want.sort_unstable();
        assert_eq!((code, named.join(" ")), (1, want.join(" ")), "{l:?}: {err}");
        assert_eq!(kavach(&dir, &["fmt"]).0, 0);
        assert_eq!(kavach(&dir, &["fmt", "--check"]).0, 0);

        // A name in the wrong style, in a module.
        write(
            &dir.join(&ours[0]),
            "fn lateFee() -> Int {\n    1\n}\n\npub fn late() -> Int {\n    lateFee()\n}\n",
        );
        let (code, out, err) = kavach(&dir, &["fix"]);
        assert_eq!(code, 0, "{l:?}: {err}");
        assert!(out.contains(&format!("{}: 1 fix", ours[0])), "{l:?}: {out}");
        for f in others {
            let text = std::fs::read_to_string(dir.join(&f)).unwrap();
            assert_eq!(text, untidy, "{l:?}: {f} is another package's");
        }
        std::fs::remove_dir_all(&dir).unwrap();
    }
}

/// `query`, `context`, `outline` and `audit`, and the MCP server.
#[test]
fn tools_for_ai_find_the_program() {
    for (i, l) in LAYOUTS.iter().enumerate() {
        let dir = project(&format!("ai {i}"), l);
        let (_, out, err) = kavach(&dir, &["query", "callers", "total"]);
        assert!(
            out.starts_with(&format!("{}:", l.main)),
            "{l:?}: {out}{err}"
        );
        let (_, out, err) = kavach(&dir, &["context", "total"]);
        let first = format!("// context for `total` in {}", l.main);
        assert!(out.starts_with(&first), "{l:?}: {out}{err}");
        let invoice = format!("{}billing/invoice.kav", l.source);
        let (_, out, err) = kavach(&dir, &["outline", &invoice]);
        assert!(out.contains("pub fn total() -> Int"), "{l:?}: {out}{err}");
        let (code, out, err) = kavach(&dir, &["audit"]);
        assert_eq!(code, 0, "{l:?}: {err}");
        assert!(out.contains("main"), "{l:?}: {out}");

        let ask = format!(
            r#"{{"jsonrpc": "2.0", "id": 1, "method": "tools/call", "params": {{"name": "kavach_run", "arguments": {{"file": "{}"}}}}}}"#,
            l.main
        );
        let mut server = Command::new(env!("CARGO_BIN_EXE_kavach"))
            .arg("mcp")
            .current_dir(&dir)
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .spawn()
            .unwrap();
        writeln!(server.stdin.take().unwrap(), "{ask}").unwrap();
        let out = server.wait_with_output().unwrap();
        let reply = String::from_utf8_lossy(&out.stdout);
        assert!(reply.contains(r"--- stdout\n30\n"), "{l:?}: {reply}");
        std::fs::remove_dir_all(&dir).unwrap();
    }
}

/// The lines `child` writes on one of its outputs, as they come.
fn lines(from: impl std::io::Read + Send + 'static) -> mpsc::Receiver<String> {
    let (tx, rx) = mpsc::channel();
    std::thread::spawn(move || {
        for line in BufReader::new(from).lines().map_while(Result::ok) {
            let _ = tx.send(line);
        }
    });
    rx
}

/// Waits for `want` among the lines, at most a minute.
fn until(rx: &mpsc::Receiver<String>, want: &str) {
    let mut seen = Vec::new();
    while let Ok(line) = rx.recv_timeout(Duration::from_secs(60)) {
        if line == want {
            return;
        }
        seen.push(line);
    }
    panic!("no line {want:?} after {seen:?}");
}

/// Changes a module while the program runs under `args`, after a file of
/// the tests folder, which is no part of it.
fn edited_while_running(dir: &Path, l: &Layout, args: &[&str]) {
    let main = "use billing.invoice.{total}\nuse std.time\n\nfn main() uses Clock {\n    for _ in 0..600 {\n        print(total())\n        time.sleep(100.ms)\n    }\n}\n";
    write(&dir.join(l.main), main);
    let mut child = Command::new(env!("CARGO_BIN_EXE_kavach"))
        .args(args)
        .current_dir(dir)
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .unwrap();
    let out = lines(child.stdout.take().unwrap());
    let err = lines(child.stderr.take().unwrap());
    until(&out, "30");
    write(&dir.join(l.tests).join("other.kav"), "fn other() {\n}\n");
    std::thread::sleep(Duration::from_secs(1));
    let module = format!("{}billing/invoice.kav", l.source);
    let text = std::fs::read_to_string(dir.join(&module)).unwrap();
    write(
        &dir.join(&module),
        &text.replace("price() * 2", "price() * 3"),
    );
    until(&out, "45");
    if args.contains(&"--watch") {
        let said = err.recv_timeout(Duration::from_secs(5)).unwrap_or_default();
        assert_eq!(said, format!("-- running again: {module} changed"), "{l:?}");
    }
    let _ = child.kill();
    let _ = child.wait();
}

#[test]
fn a_change_runs_again_and_hot() {
    for (i, l) in LAYOUTS.iter().enumerate() {
        for (w, args) in [
            &["run", "--watch"][..],
            &["run", "--watch", l.main],
            &["run", "--hot"],
            &["run", "--hot", "--native"],
        ]
        .iter()
        .enumerate()
        {
            let dir = project(&format!("watch {i} {w}"), l);
            edited_while_running(&dir, l, args);
            let _ = std::fs::remove_dir_all(&dir);
        }
    }
}

/// `kavach new` writes the usual layout, and nothing about it.
#[test]
fn a_new_project_has_the_usual_layout() {
    let dir = folder("new");
    assert_eq!(kavach(&dir, &["new", "demo"]).0, 0);
    assert!(dir.join("demo/src/main.kav").is_file());
    let toml = std::fs::read_to_string(dir.join("demo/kavach.toml")).unwrap();
    assert!(!toml.contains("layout"), "{toml}");
    std::fs::remove_dir_all(&dir).unwrap();
}
