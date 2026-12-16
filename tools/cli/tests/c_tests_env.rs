// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! `kavach test` on code that calls C and reads the environment (spec
//! 11.2, 11.8): the fake one, the empty one a `test` block has, and the
//! real one it asks for.

use std::process::Command;

/// A native test given `with Env = fake` reads the fake environment, the
/// same values the interpreter gives; one that says nothing of it an
/// empty one, but for `--env` values; `with Env = fake(vars: {...})` the
/// test's own, which win over those; and `with Env = real` the real one.
#[test]
fn native_tests_get_the_env_fake() {
    let program = "extern c \"c\" {
    fn llabs(n: Int) -> Int
}

fn magnitude(n: Int) -> Int {
    unsafe { llabs(n) }
}

fn shown(name: String) -> String uses Env {
    const value = reveal(env(name) catch _ => return `{name} is not set`)
    `{name} = \"{value}\"`
}

test \"native code fakes the environment\" uses Env with Env = fake {
    assert magnitude(-1) == 1
    for name in [\"APP_NAME\", \"APP_MODE\", \"APP_ZONE\", \"KAVACH_FAKE_PROBE\"] {
        print(shown(name))
    }
}

test \"the interpreter fakes it the same\" uses Env with Env = fake {
    for name in [\"APP_NAME\", \"APP_MODE\", \"APP_ZONE\", \"KAVACH_FAKE_PROBE\"] {
        print(shown(name))
    }
}

test \"the empty environment\" uses Env {
    assert magnitude(-1) == 1
    const why = env(\"KAVACH_FAKE_PROBE\") catch e => `{e}`
    print(reveal(why))
    print(`given {reveal(env(\"KAVACH_GIVEN\") catch \"nothing\")}`)
}

test \"the test's own variables\" uses Env with Clock = fake, Env = fake(vars: {\"KAVACH_OWN\": `two\\nlines \"q\"`, \"KAVACH_GIVEN\": \"by the test\"}) {
    assert magnitude(-1) == 1
    print(`own {reveal(try env(\"KAVACH_OWN\"))}, {reveal(try env(\"KAVACH_GIVEN\"))}, {reveal(try env(\"KAVACH_OTHER\"))}`)
    print(shown(\"KAVACH_FAKE_PROBE\").len())
}

test \"the interpreter's the same\" uses Env with Env = fake(vars: {\"KAVACH_OWN\": `two\\nlines \"q\"`, \"KAVACH_GIVEN\": \"by the test\"}) {
    print(`own {reveal(try env(\"KAVACH_OWN\"))}, {reveal(try env(\"KAVACH_GIVEN\"))}, {reveal(try env(\"KAVACH_OTHER\"))}`)
}

test \"a wrong name\" uses Env with Env = fake(vars: {\"MY PORT\": \"1\"}) {
    print(\"not reached\")
}

test \"the real environment\" uses Env with Env = real {
    assert magnitude(-1) == 1
    print(`real {shown(\"KAVACH_FAKE_PROBE\")}`)
}
";
    let dir = std::path::Path::new(env!("CARGO_TARGET_TMPDIR"))
        .join(format!("kavach-ctests-env-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(dir.join("src")).unwrap();
    let toml = "[package]\nname = \"envfake\"\nunsafe = true\n";
    std::fs::write(dir.join("kavach.toml"), toml).unwrap();
    std::fs::write(dir.join("src/main.kav"), program).unwrap();
    // A variable of our own, set for real: only `with Env = real` reads it.
    let mut kavach = Command::new(env!("CARGO_BIN_EXE_kavach"));
    kavach.args(["test", "--env", "KAVACH_GIVEN=by hand"]);
    kavach.args(["--env", "KAVACH_OTHER=other"]);
    kavach.env("KAVACH_FAKE_PROBE", "kavach-real-probe");
    let out = kavach.arg(dir.join("src/main.kav")).output().unwrap();
    let code = out.status.code();
    let text = |b: &[u8]| String::from_utf8_lossy(b).into_owned();
    let out = text(&out.stdout) + &text(&out.stderr);
    assert_eq!(out.matches("kavach-real-probe").count(), 1, "{out}");
    assert!(
        out.contains("real KAVACH_FAKE_PROBE = \"kavach-real-probe\""),
        "{out}"
    );
    let empty = "environment variable `KAVACH_FAKE_PROBE` is not set: a test's environment is empty. Set it for this test with `with Env = fake(vars: {\"KAVACH_FAKE_PROBE\": \"…\"})` after the test's `uses`, fill it with `kavach test --env KAVACH_FAKE_PROBE=…`, or write `with Env = real` to read the real one (spec 11.8)\ngiven by hand\n";
    assert!(out.contains(empty), "{out}");
    // The test's own win over `--env`, in both engines.
    let own = "own two\nlines \"q\", by the test, other\n";
    assert_eq!(out.matches(own).count(), 2, "{out}");
    let wrong = "panic: `MY PORT` is not a variable name";
    assert!(out.contains(wrong) && !out.contains("not reached"), "{out}");
    let names = ["APP_NAME", "APP_MODE", "APP_ZONE", "KAVACH_FAKE_PROBE"];
    let printed: Vec<&str> = (out.lines())
        .filter(|l| names.iter().any(|n| l.starts_with(&format!("{n} "))))
        .collect();
    // Each name once in each engine, with the same value.
    assert_eq!(printed.len(), 8, "{out}");
    for line in &printed {
        assert_eq!(printed.iter().filter(|l| *l == line).count(), 2, "{out}");
    }
    // Seed 1 gives both kinds: a set name and one not set.
    assert!(out.contains("APP_NAME = \"shop\""), "{out}");
    assert!(out.contains("APP_ZONE is not set"), "{out}");
    assert!(
        out.lines()
            .any(|l| l == "✓ test \"native code fakes the environment\""),
        "{out}"
    );
    assert!(out.contains("6 passed, 1 failed"), "{out}");
    assert_eq!(code, Some(1), "{out}");
    let _ = std::fs::remove_dir_all(&dir);
}
