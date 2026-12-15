// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! A `test` block with `with Ai = real` runs only under `kavach test
//! --real-ai` (spec 11.8), in the interpreter and in native code (a
//! test that reaches C, 11.2). The model is a fake server on this
//! machine: no real API is called.

mod ai_fake;

use ai_fake::{answer, fake_server, test_with};

const KEY: [(&str, &str); 1] = [("ANTHROPIC_API_KEY", "sk-fake")];

const REFUND: &str = r#"type Yes {
    ok: Bool
}

test "adds" {
    assert 1 + 1 == 2
}

test "a real refund" with Ai = real {
    assert (try ask<Yes>("Refund order 7?")).ok
}
"#;

/// The same, where native code asks: the test reaches C first.
const NATIVE: &str = r#"extern c "c" {
    fn llabs(n: Int) -> Int
}

type Yes {
    ok: Bool
}

test "adds" {
    assert 1 + 1 == 2
}

test "a real refund" with Ai = real {
    const seven = unsafe { llabs(-7) }
    assert seven == 7
    assert (try ask<Yes>("Refund order 7?")).ok
}
"#;

const SKIPPED: &str = "  skipped: test \"a real refund\": it asks a real model; \
                       run it with kavach test --real-ai\n";

#[test]
fn without_the_flag_it_is_skipped_and_nothing_is_sent() {
    for program in [REFUND, NATIVE] {
        // A connection would wait here, even unanswered.
        let server = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
        server.set_nonblocking(true).unwrap();
        let url = format!("http://{}", server.local_addr().unwrap());
        let out = test_with(program, &url, &KEY, &[]);
        assert!(out.contains(SKIPPED), "{out}");
        assert!(out.contains("1 passed, 0 failed, 1 skipped\n"), "{out}");
        let none = server.accept().unwrap_err().kind();
        assert_eq!(none, std::io::ErrorKind::WouldBlock, "{out}");
    }
}

#[test]
fn with_the_flag_it_asks_the_model() {
    for program in [REFUND, NATIVE] {
        for (ok, count) in [
            (true, "2 passed, 0 failed\n"),
            (false, "1 passed, 1 failed\n"),
        ] {
            let (url, server) = fake_server(vec![answer(&format!("{{\"ok\":{ok}}}"), "end_turn")]);
            let out = test_with(program, &url, &KEY, &["--real-ai"]);
            assert!(out.contains(count), "{out}");
            assert!(!out.contains("skipped"), "{out}");
            assert_eq!(server.join().unwrap().len(), 1, "{out}");
        }
    }
}

/// `--test` of that block alone needs the flag too, and a skipped test
/// doesn't fail the run.
#[test]
fn a_skipped_test_alone_exits_with_0() {
    let dir = std::path::Path::new(env!("CARGO_TARGET_TMPDIR"))
        .join(format!("kavach-ai-skipped-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let file = dir.join("ask.kav");
    std::fs::write(&file, REFUND).unwrap();
    let out = std::process::Command::new(env!("CARGO_BIN_EXE_kavach"))
        .arg("test")
        .arg(&file)
        .args(["--test", "a real refund"])
        .env("ANTHROPIC_API_KEY", "sk-fake")
        .env("KAVACH_AI_URL", "http://127.0.0.1:0")
        .output()
        .unwrap();
    std::fs::remove_dir_all(&dir).unwrap();
    let printed = String::from_utf8_lossy(&out.stdout);
    assert_eq!(out.status.code(), Some(0), "{printed}");
    assert!(printed.contains(SKIPPED), "{printed}");
    assert!(
        printed.contains("0 passed, 0 failed, 1 skipped\n"),
        "{printed}"
    );
}
