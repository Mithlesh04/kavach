// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! `kavach test` on code that calls C and uses the network (spec 11.2):
//! a native test given `with Net = fake` meets the interpreter's fake
//! network, with the same answers and errors, and reaches nothing real.

use std::process::Command;

const PROGRAM: &str = r#"use std.http
use std.net

extern c "c" {
    fn llabs(n: Int) -> Int
}

fn magnitude(n: Int) -> Int {
    unsafe { llabs(n) }
}

fn visit(address: String, request: String) -> String ! NetError uses Net {
    const conn = try net.connect(address)
    conn.set_no_delay(true)
    try conn.write(request.bytes())
    const answer = try conn.read()
    const more = try conn.read()
    const peer = conn.peer()
    conn.close()
    const text = (answer ?? Bytes([])).text() ?? "not text"
    const flat = text.replace(`\u{D}\n`, " | ")
    `{peer} said {flat} then {(more ?? Bytes([])).len()}`
}

fn secure(address: String) -> String ! NetError uses Net {
    const conn = try net.connect_tls(address)
    const again = try conn.start_tls("host1.test")
    `{again.peer()} {conn.protocol() ?? "no protocol"}`
}

fn listens(address: String) -> String ! NetError uses Net {
    const listener = try net.listen(address)
    listener.close()
    "listening"
}

fn binds(address: String) -> String ! NetError uses Net {
    const socket = try net.bind(address)
    socket.close()
    "bound"
}

fn quic(address: String) -> String ! NetError uses Net {
    const conn = try net.connect_quic(address, ["h3"])
    conn.close()
    "quic"
}

fn fetch(url: String) -> String ! HttpError uses Net {
    const response = try http.get(url)
    `{response.status} {response.body.text() ?? "not text"}`
}

fn tour() uses Net {
    for n in 0..6 {
        const address = `host{n}.test:80`
        const asked = visit(address, `GET / HTTP/1.1\u{D}\nhost: host{n}.test\u{D}\n\u{D}\n`) catch e => `{e}`
        print(`net http {asked}`)
        const pinged = visit(address, "ping") catch e => `{e}`
        print(`net ping {pinged}`)
    }
    const tls = secure("host1.test:443") catch e => `{e}`
    print(`net tls {tls}`)
    for url in ["http://host2.test/", "http://host5.test/", "http://host0.test/"] {
        const fetched = fetch(url) catch e => `{e}`
        print(`net get {fetched}`)
    }
    for address in ["127.0.0.1:0", "host2.test:80"] {
        const l = listens(address) catch e => `{e}`
        const b = binds(address) catch e => `{e}`
        const q = quic(address) catch e => `{e}`
        print(`net others {l} {b} {q}`)
    }
}

// The HTTP client times its requests (14.11.11): a native test reads
// only the fake clock (11.5).
test "native code fakes the network" uses Net with Net = fake, Clock = fake {
    assert magnitude(-1) == 1
    tour()
}

test "the interpreter fakes it the same" uses Net with Net = fake {
    tour()
}

test "the real network" uses Net {
    assert magnitude(-1) == 1
    const said = visit("127.0.0.1:9", "ping") catch e => `{e}`
    print(said)
}
"#;

#[test]
fn native_tests_get_the_net_fake() {
    let dir = std::path::Path::new(env!("CARGO_TARGET_TMPDIR"))
        .join(format!("kavach-ctests-netfake-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(dir.join("src")).unwrap();
    let toml = "[package]\nname = \"netfake\"\nunsafe = true\n";
    std::fs::write(dir.join("kavach.toml"), toml).unwrap();
    std::fs::write(dir.join("src/main.kav"), PROGRAM).unwrap();
    let out = Command::new(env!("CARGO_BIN_EXE_kavach"))
        .arg("test")
        .arg(dir.join("src/main.kav"))
        .output()
        .unwrap();
    let code = out.status.code();
    let out = format!(
        "{}{}",
        String::from_utf8_lossy(&out.stdout),
        String::from_utf8_lossy(&out.stderr)
    );
    let printed: Vec<&str> = out.lines().filter(|l| l.starts_with("net ")).collect();
    // Each line once in each engine, the same.
    assert_eq!(printed.len(), 36, "{out}");
    for line in &printed {
        assert_eq!(printed.iter().filter(|l| *l == line).count(), 2, "{out}");
    }
    for line in [
        "net http Refused(address: \"host0.test:80\")",
        "net ping TimedOut(address: \"host1.test:80\")",
        "net http host5.test:80 said HTTP/1.1 404 Not Found | content-type: text/plain | content-length: 0 | connection: close |  |  then 0",
        "net ping host5.test:80 said  then 0",
        "net tls host1.test:443 no protocol",
        "net get 404 ",
        "net others TimedOut(address: \"127.0.0.1:0\") TimedOut(address: \"127.0.0.1:0\") TimedOut(address: \"127.0.0.1:0\")",
        "net others TimedOut(address: \"host2.test:80\") TimedOut(address: \"host2.test:80\") TimedOut(address: \"host2.test:80\")",
    ] {
        assert!(printed.contains(&line), "no {line:?} in:\n{out}");
    }
    let real = "  not run: test \"the real network\": uses the real Net, which a native test may not reach: give it `with Net = fake`";
    for line in ["✓ test \"native code fakes the network\"", real] {
        assert!(out.lines().any(|l| l == line), "{out}");
    }
    assert!(out.contains("2 passed, 0 failed, 1 not run"), "{out}");
    assert_eq!(code, Some(0), "{out}");
    let _ = std::fs::remove_dir_all(&dir);
}
