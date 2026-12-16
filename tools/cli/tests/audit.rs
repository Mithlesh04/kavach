// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! `kavach audit` (spec 10.5) lists unsafe code, revealed secrets, calls
//! of `audited fn`s (10.15) and capability use.

use std::fs;
use std::process::Command;

#[test]
fn audit_lists_unsafe_reveal_and_capability_use() {
    let dir = std::path::Path::new(env!("CARGO_TARGET_TMPDIR"))
        .join(format!("kavach-audit-{}", std::process::id()));
    fs::create_dir_all(dir.join("src")).unwrap();
    fs::write(
        dir.join("kavach.toml"),
        "[package]\nname = \"audit-demo\"\nunsafe = true\n",
    )
    .unwrap();
    fs::write(
        dir.join("src/main.kav"),
        r#"extern c "m" {
    fn sqrt(x: Float) -> Float
}

fn risky(x: Float) -> Float {
    unsafe {
        sqrt(x)
    }
}

fn charge(secret card: String) {
    const shown = reveal(card)
    print(shown.len())
}

type Query {
    text: String
}

literal sql: Query check check_sql

fn check_sql(text: String) -> [LiteralProblem] {
    []
}

/// SQL known only when the program runs (spec 10.15).
audited fn dynamic(text: String) -> Query {
    Query(text: text)
}

fn main() {
    print(risky(2.0))
    charge("4111")
    print(sql"select 1".text)
    print(dynamic("select 2").text)
}
"#,
    )
    .unwrap();
    let out = Command::new(env!("CARGO_BIN_EXE_kavach"))
        .arg("audit")
        .arg("src/main.kav")
        .current_dir(&dir)
        .output()
        .unwrap();
    // Without a file, inside the project: the same places, relative to
    // where `kavach` runs, so the list is the same on every machine.
    let whole = Command::new(env!("CARGO_BIN_EXE_kavach"))
        .arg("audit")
        .current_dir(&dir)
        .output()
        .unwrap();
    let _ = fs::remove_dir_all(&dir);
    let listed = String::from_utf8_lossy(&whole.stdout);
    assert!(listed.contains("  src/main.kav:"), "{listed}");
    assert!(out.status.success());
    let text = String::from_utf8_lossy(&out.stdout).into_owned();
    for needle in [
        "unsafe code:",
        "extern c \"m\" fn sqrt",
        "unsafe block",
        "revealed secrets:",
        "reveal(…)",
        "capability use:",
        "fn charge: Console",
        "audited calls:",
        "dynamic(…)",
        // `Console` when `kavach.toml` leaves the defaults out.
        "default capabilities:\n  audit-demo: Console (used by charge, main)\n",
    ] {
        assert!(text.contains(needle), "missing {needle:?} in:\n{text}");
    }
}

/// Each file with a length limit of its own (spec 12.1), with how long it
/// is now, in text and as JSON lines, where an empty list has none.
#[test]
fn audit_lists_each_files_own_length_limit() {
    let dir = std::path::Path::new(env!("CARGO_TARGET_TMPDIR"))
        .join(format!("kavach-audit-limits-{}", std::process::id()));
    fs::create_dir_all(dir.join("src")).unwrap();
    fs::write(dir.join("src/main.kav"), "fn main() {\n    print(1)\n}\n").unwrap();
    let audit = |toml: &str, flags: &[&str]| {
        let toml = format!("[package]\nname = \"shop\"\n{toml}");
        fs::write(dir.join("kavach.toml"), toml).unwrap();
        let mut command = Command::new(env!("CARGO_BIN_EXE_kavach"));
        let out = command.arg("audit").args(flags).current_dir(&dir).output();
        let out = out.unwrap();
        let err = String::from_utf8_lossy(&out.stderr);
        assert!(out.status.success(), "{flags:?}: {err}");
        String::from_utf8_lossy(&out.stdout).into_owned()
    };
    let limits = "\n[limits]\nfile_lines = 400\n\n[limits.files]\n\"src/main.kav\" = 3_000\n\"old.kav\" = 20\n";
    let text = audit(limits, &[]);
    let want = "length limits:\n  old.kav: limit 20, not 400 (there is no such file)\n  src/main.kav: limit 3000, not 400 (has 3 lines)\n";
    assert!(text.ends_with(want), "{text}");
    let json = audit(limits, &["--fail-on-unsafe", "--format", "json"]);
    let want = [
        r#"{"list":"capability use","file":"src/main.kav","line":1,"what":"fn main: Console"}"#,
        r#"{"list":"default capabilities","what":"shop: Console (used by main)"}"#,
        r#"{"list":"length limits","what":"old.kav: limit 20, not 400 (there is no such file)"}"#,
        r#"{"list":"length limits","what":"src/main.kav: limit 3000, not 400 (has 3 lines)"}"#,
    ];
    assert_eq!(json.lines().collect::<Vec<_>>(), want);
    let text = audit("", &["src/main.kav"]);
    assert!(text.ends_with("length limits:\n  nothing\n"), "{text}");
    let _ = fs::remove_dir_all(&dir);
}

/// Only the program's own functions are listed: a program that only
/// reads lists no `fs.write` of the standard library. With
/// `--fail-on-unsafe`, unsafe code fails the audit (exit 1).
#[test]
fn audit_lists_what_the_program_has_and_can_fail_on_unsafe() {
    let dir = std::path::Path::new(env!("CARGO_TARGET_TMPDIR"))
        .join(format!("kavach-audit-reach-{}", std::process::id()));
    fs::create_dir_all(&dir).unwrap();
    fs::write(
        dir.join("reads.kav"),
        "use std.fs\n\nfn main() ! Error {\n    print(try fs.read_text(\"notes.txt\"))\n}\n",
    )
    .unwrap();
    // `unsafe` needs a package that allows it (spec 6.4).
    fs::create_dir_all(dir.join("risky/src")).unwrap();
    fs::write(
        dir.join("risky/kavach.toml"),
        "[package]\nname = \"risky\"\nunsafe = true\n",
    )
    .unwrap();
    fs::write(
        dir.join("risky/src/main.kav"),
        "extern c \"m\" {\n    fn sqrt(x: Float) -> Float\n}\n\nfn main() {\n    print(unsafe { sqrt(2.0) })\n}\n",
    )
    .unwrap();
    let audit = |args: &[&str]| {
        Command::new(env!("CARGO_BIN_EXE_kavach"))
            .arg("audit")
            .args(args)
            .current_dir(&dir)
            .output()
            .unwrap()
    };
    let reads = audit(&["reads.kav"]);
    let fails = audit(&["--fail-on-unsafe", "risky/src/main.kav"]);
    let passes = audit(&["--fail-on-unsafe", "reads.kav"]);
    let _ = fs::remove_dir_all(&dir);
    let text = String::from_utf8_lossy(&reads.stdout);
    assert!(reads.status.success(), "{text}");
    let uses = text.split("capability use:\n").nth(1).unwrap_or("");
    let uses = uses.split("default capabilities:").next().unwrap_or("");
    assert!(uses.starts_with("  reads.kav:3  fn main: "), "{text}");
    assert_eq!(
        uses.lines().count(),
        1,
        "no standard library function: {text}"
    );
    assert!(
        uses.contains("Fs.read") && !uses.contains("Fs.write"),
        "{text}"
    );
    assert_eq!(fails.status.code(), Some(1));
    assert!(String::from_utf8_lossy(&fails.stdout).contains("unsafe block"));
    assert_eq!(passes.status.code(), Some(0));
}

/// Each package's default capabilities, each with the functions that use
/// it (spec 8.1, rule 7; decision 0148): the program's own from its
/// `kavach.toml`, and a dependency's from its own, here `default = []`.
#[test]
fn audit_lists_each_packages_default_capabilities() {
    let dir = std::path::PathBuf::from(env!("CARGO_TARGET_TMPDIR"))
        .join(format!("kavach-audit-defaults-{}", std::process::id()));
    let _ = fs::remove_dir_all(&dir);
    fs::create_dir_all(dir.join("src")).unwrap();
    fs::create_dir_all(dir.join("quiet/src")).unwrap();
    fs::write(
        dir.join("kavach.toml"),
        "[package]\nname = \"shop\"\n\n[capabilities]\ndefault = [\"Console\", \"Fs.read\", \"Random\"]\n\n[dependencies]\nquiet = { path = \"quiet\" }\n",
    )
    .unwrap();
    fs::write(
        dir.join("src/main.kav"),
        "use std.fs\nuse quiet\n\nfn notes() -> String ! Error {\n    try fs.read_text(\"notes.txt\")\n}\n\nfn main() ! Error {\n    print(quiet.double(2))\n    print(try notes())\n}\n",
    )
    .unwrap();
    fs::write(
        dir.join("quiet/kavach.toml"),
        "[package]\nname = \"quiet\"\n\n[capabilities]\ndefault = []\n",
    )
    .unwrap();
    fs::write(
        dir.join("quiet/src/lib.kav"),
        "pub(out) fn double(x: Int) -> Int {\n    x * 2\n}\n",
    )
    .unwrap();
    let out = Command::new(env!("CARGO_BIN_EXE_kavach"))
        .arg("audit")
        .current_dir(&dir)
        .output()
        .unwrap();
    let _ = fs::remove_dir_all(&dir);
    let text = String::from_utf8_lossy(&out.stdout);
    let said = String::from_utf8_lossy(&out.stderr);
    assert!(out.status.success(), "{text}{said}");
    let defaults = text.split("default capabilities:\n").nth(1).unwrap_or("");
    let defaults = defaults.split("length limits:").next().unwrap_or("");
    assert_eq!(
        defaults,
        "  shop: Console (used by main), Fs.read (used by notes, main), Random (unused)\n  quiet: none\n",
        "{text}"
    );
}

/// An agent that makes two calls, its audit log in `format`, signed with
/// the key in `AUDIT_KEY` when `signed`.
fn chained_project(name: &str, format: &str, signed: bool) -> std::path::PathBuf {
    let dir = std::path::Path::new(env!("CARGO_TARGET_TMPDIR"))
        .join(format!("kavach-audit-{name}-{}", std::process::id()));
    let _ = fs::remove_dir_all(&dir);
    fs::create_dir_all(dir.join("src")).unwrap();
    fs::write(dir.join("kavach.toml"), "[package]\nname = \"chain\"\n").unwrap();
    let key = if signed {
        ", signing_key_env: \"AUDIT_KEY\""
    } else {
        ""
    };
    let program = format!(
        "type PayError = Declined | Denied(reason: String)

capability Payments {{
    fn pay(n: Int) -> Int ! PayError
}}

type Till: Payments {{
    fn pay(self, n: Int) -> Int ! PayError {{
        n
    }}
}}

agent Bot {{
    settings AgentSettings(audit: Audit(file: \"audit.log\", format: AuditFormat.{format}{key}), state: false, journal: false)
    can Payments.pay
    on charge(n: Int) -> Int ! Error {{
        try Payments.pay(n)
    }}
}}

fn main() ! Error {{
    const bot = Bot.start(Payments: Till())
    print(try bot.charge(1) + try bot.charge(2))
}}
"
    );
    fs::write(dir.join("src/main.kav"), program).unwrap();
    dir
}

/// Runs `kavach` with `args` in `dir`, with `AUDIT_KEY` set to `key`.
fn kavach_in(dir: &std::path::Path, args: &[&str], key: &str) -> std::process::Output {
    let mut cmd = Command::new(env!("CARGO_BIN_EXE_kavach"));
    cmd.args(args).current_dir(dir).env("AUDIT_KEY", key);
    cmd.output().unwrap()
}

/// Each record carries the hash of the one before (spec 8.6, decision
/// 0186), in both engines, across runs; `kavach audit verify` checks the
/// chain and names the record a change breaks.
#[test]
fn audit_records_chain_and_verify_finds_a_change() {
    for native in [false, true] {
        let dir = chained_project(&format!("chain-{native}"), "Text", false);
        let run: &[&str] = if native {
            &["run", "--native", "src/main.kav"]
        } else {
            &["run", "src/main.kav"]
        };
        for _ in 0..2 {
            let out = kavach_in(&dir, run, "");
            assert!(
                out.status.success(),
                "{}",
                String::from_utf8_lossy(&out.stderr)
            );
        }
        let log = fs::read_to_string(dir.join("audit.log")).unwrap();
        assert!(
            log.contains(&format!("  prev: {}\n", "0".repeat(64))),
            "{log}"
        );
        let ok = kavach_in(&dir, &["audit", "verify", "audit.log"], "");
        let shown = String::from_utf8_lossy(&ok.stdout);
        assert!(ok.status.success(), "native: {native}: {shown}{log}");
        assert!(
            shown.starts_with("ok: 4 records, each following the one before"),
            "{shown}"
        );
        fs::write(
            dir.join("audit.log"),
            log.replacen("pay(n: 1)", "pay(n: 9)", 1),
        )
        .unwrap();
        let broken = kavach_in(&dir, &["audit", "verify", "audit.log"], "");
        let shown = String::from_utf8_lossy(&broken.stdout);
        assert_eq!(broken.status.code(), Some(1), "{shown}");
        assert!(
            shown.contains("record 2 at line 5: its prev is not the hash of record 1"),
            "{shown}"
        );
        let _ = fs::remove_dir_all(&dir);
    }
}

/// With `signing_key_env`, each JSON line is signed with Ed25519: the
/// public key checks it, another key doesn't, and the secret key is never
/// written. A key that isn't set stops the program when the agent starts.
#[test]
fn signed_audit_records_check_with_the_public_key() {
    use kavach_runtime_net::crypto::{ed25519_public, ed25519_secret};
    let b64 = |b: &[u8]| kavach_runtime_core::base64::encode(b, false, true);
    let secret = ed25519_secret();
    let (key, public) = (b64(&secret), b64(&ed25519_public(&secret).unwrap()));
    let other = b64(&ed25519_public(&ed25519_secret()).unwrap());
    for native in [false, true] {
        let dir = chained_project(&format!("signed-{native}"), "JsonLines", true);
        let run: &[&str] = if native {
            &["run", "--native", "src/main.kav"]
        } else {
            &["run", "src/main.kav"]
        };
        let unset = kavach_in(&dir, run, "");
        let stderr = String::from_utf8_lossy(&unset.stderr);
        assert!(!unset.status.success(), "native: {native}");
        assert!(
            stderr.contains("the audit log's signing key AUDIT_KEY is not set"),
            "{stderr}"
        );
        let out = kavach_in(&dir, run, &key);
        assert!(
            out.status.success(),
            "{}",
            String::from_utf8_lossy(&out.stderr)
        );
        let log = fs::read_to_string(dir.join("audit.log")).unwrap();
        assert!(
            log.lines().all(|l| l.contains("\",\"signature\":\"")),
            "{log}"
        );
        assert!(!log.contains(&key), "{log}");
        let ok = kavach_in(
            &dir,
            &["audit", "verify", "audit.log", "--key", &public],
            "",
        );
        let shown = String::from_utf8_lossy(&ok.stdout);
        assert!(
            shown.starts_with("ok: 2 records") && shown.contains("each signed by the key"),
            "native: {native}: {shown}{log}"
        );
        let wrong = kavach_in(&dir, &["audit", "verify", "audit.log", "--key", &other], "");
        let shown = String::from_utf8_lossy(&wrong.stdout);
        assert_eq!(wrong.status.code(), Some(1), "{shown}");
        assert!(
            shown.contains("record 1 at line 1: it is not signed by the key"),
            "{shown}"
        );
        let _ = fs::remove_dir_all(&dir);
    }
}

/// `kavach test`, in both engines, and a dry run write nothing into the
/// project's audit log, a handler's panic neither (spec 8.5, 8.6).
#[test]
fn a_test_and_a_dry_run_write_no_audit_log() {
    const PROGRAM: &str = "extern c \"c\" {
    fn llabs(n: Int) -> Int
}

type PayError = Declined | Denied(reason: String)

capability Pay {
    fn refund(n: Int) -> Int ! PayError
}

type Till: Pay {
    fn refund(self, n: Int) -> Int ! PayError { n }
}

agent Desk {
    settings AgentSettings(audit: Audit(file: \"audit.log\"))
    can Pay

    on go(n: Int) -> Int ! Error {
        const _r = try Pay.refund(n)
        [1][n]
    }
}

fn tried(n: Int) -> Int {
    Desk.start(Pay: Till()).go(n) catch _ => -1
}

fn main() {
    print(tried(0))
    print(tried(5))
}

test \"interpreted\" uses Pay {
    assert tried(0) == 1 and tried(5) == -1
}

test \"native\" uses Pay with Pay = Till() {
    assert unsafe { llabs(-3) } == 3
    assert tried(0) == 1 and tried(5) == -1
}
";
    let dir = std::path::Path::new(env!("CARGO_TARGET_TMPDIR"))
        .join(format!("kavach-audit-untouched-{}", std::process::id()));
    let _ = fs::remove_dir_all(&dir);
    fs::create_dir_all(dir.join("src")).unwrap();
    let toml = "[package]\nname = \"desk\"\nunsafe = true\n";
    fs::write(dir.join("kavach.toml"), toml).unwrap();
    fs::write(dir.join("src/main.kav"), PROGRAM).unwrap();
    let run = |args: &[&str]| {
        let out = kavach_in(&dir, args, "");
        String::from_utf8_lossy(&out.stdout).into_owned() + &String::from_utf8_lossy(&out.stderr)
    };
    let log = || fs::read_to_string(dir.join("audit.log")).unwrap_or_default();
    assert!(run(&["test", "src/main.kav"]).contains("2 passed, 0 failed"));
    assert_eq!(log(), "");
    run(&["run", "src/main.kav"]);
    let before = log();
    assert!(before.contains("go panicked: "), "{before}");
    assert!(run(&["test", "src/main.kav"]).contains("2 passed, 0 failed"));
    let dry = run(&["run", "--dry-run", "src/main.kav"]);
    assert!(dry.contains("go panicked: "), "{dry}");
    assert_eq!(log(), before);
    let _ = fs::remove_dir_all(&dir);
}
