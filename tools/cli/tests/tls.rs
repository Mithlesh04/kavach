// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! TLS servers and mutual TLS (spec 14.10): a Kavach server proves who it
//! is with its certificate and asks each client for one; a client trusts
//! a private certificate authority (`roots`) and shows its own. The
//! certificates are made for the test with `openssl`, so no private key
//! is kept in the repository. The server reads the names on the client's
//! certificate (decision 0099). And TLS begins on a plain connection, as
//! PostgreSQL's `SSLRequest` does: `start_tls` and `accept_tls`. With the
//! same certificates, `http.serve` answers HTTP/3 over QUIC beside its TCP
//! side (spec 14.11), hostile requests included. And a client that
//! trusts the system's certificate store (`roots: "system"`) trusts what
//! the store holds, and nothing else.

use std::path::Path;
use std::process::Command;

const PROGRAM: &str = "use std.cli
use std.fs
use std.net

fn serve(listener: Listener) ! NetError uses Net {
    while true {
        const conn = try listener.accept()
        const got = try conn.read()
        // Whose certificate it was (decision 0099).
        const who = if let c = conn.client_cert() {
            `{c.common_name} {c.dns} {c.uris}`
        } else {
            \"nobody\"
        }
        try conn.write(`hello, {text_of(got)} from {who}`.bytes())
        conn.close()
    }
}

// PostgreSQL's way: plain text first, then TLS on the same connection.
fn upgrade_one(listener: Listener, cert: String, secret key: String) ! NetError uses Net {
    const plain = try listener.accept()
    const _asked = try plain.read()
    try plain.write(\"S\".bytes())
    const conn = try plain.accept_tls(cert, key)
    const got = try conn.read()
    try conn.write(`over tls: {text_of(got)}`.bytes())
    conn.close()
}

fn text_of(data: Bytes?) -> String {
    if let d = data { d.text() ?? \"?\" } else { \"-\" }
}

fn main() ! Error {
    const dir = cli.args()[0]
    const ca = try fs.read_text(`{dir}/ca.pem`)
    const cert = try fs.read_text(`{dir}/server.pem`)
    const key = try fs.read_text(`{dir}/server.key`)
    const listener = try net.listen_tls(\"127.0.0.1:0\", cert, key, protocols: [\"kv\"], clients: ca)
    const server = spawn serve(listener)
    const address = listener.address()
    // A client that never starts its handshake holds up no one.
    const silent = try net.connect(address)

    // A client the server trusts, which trusts the server.
    const mine = try fs.read_text(`{dir}/client.pem`)
    const my_key = try fs.read_text(`{dir}/client.key`)
    const conn = try net.connect_tls(address, [\"kv\"], roots: ca, cert: mine, key: my_key)
    try conn.write(\"client\".bytes())
    const answer = try conn.read()
    print(text_of(answer))
    print(conn.protocol() ?? \"-\")
    // The server's certificate, for channel binding (spec 14.10).
    print((conn.peer_certificate() ?? Bytes([])).len() > 100)
    conn.close()

    // Without a certificate, the server refuses the client: while
    // connecting, or at the first read.
    const refused = match net.connect_tls(address, roots: ca) {
        ok(a) => {
            a.write(\"me\".bytes()) catch e => {}
            const reply = a.read() catch e => none
            reply.is_none()
        }
        err(e) => true
    }
    print(if refused { \"refused\" } else { \"served!\" })

    // Without the private authority, the client refuses the server.
    const trusted = match net.connect_tls(address, cert: mine, key: my_key) {
        ok(c) => true
        err(e) => false
    }
    print(if trusted { \"trusted!\" } else { \"server not trusted\" })

    // TLS begun on a plain connection, on both sides (spec 14.10).
    const plain_listener = try net.listen(\"127.0.0.1:0\")
    const _upgrader = spawn upgrade_one(plain_listener, cert, key)
    const plain = try net.connect(plain_listener.address())
    try plain.write(\"TLS?\".bytes())
    print(text_of(try plain.read()))
    const secured = try plain.start_tls(\"127.0.0.1\", roots: ca).timeout(5.seconds)
    try secured.write(\"hi\".bytes())
    print(text_of(try secured.read()))
    print((secured.peer_certificate() ?? Bytes([])).len() > 100)
    secured.close()
    silent.close()
}
";

/// The test's own `openssl` settings, so any `openssl` on the PATH works,
/// even one whose own settings file isn't where it looks (Anaconda's).
const OPENSSL_CONF: &str = "[req]
distinguished_name = dn
x509_extensions = ca
[dn]
[ca]
subjectKeyIdentifier = hash
authorityKeyIdentifier = keyid:always,issuer
basicConstraints = critical,CA:true
";

fn openssl(dir: &Path, args: &[&str]) {
    let conf = dir.join("openssl.cnf");
    std::fs::write(&conf, OPENSSL_CONF).unwrap();
    let out = Command::new("openssl")
        .args(args)
        .env("OPENSSL_CONF", &conf)
        .current_dir(dir)
        .output()
        .expect("openssl, to make the test's certificates");
    assert!(
        out.status.success(),
        "openssl {args:?}: {}",
        String::from_utf8_lossy(&out.stderr)
    );
}

/// A certificate authority, and a server and a client certificate it
/// signed.
fn certificates(dir: &Path) {
    let ec = [
        "-newkey",
        "ec",
        "-pkeyopt",
        "ec_paramgen_curve:P-256",
        "-nodes",
    ];
    let mut ca = vec!["req", "-x509", "-days", "1", "-subj", "/CN=Kavach Test CA"];
    ca.extend(ec);
    ca.extend(["-keyout", "ca.key", "-out", "ca.pem"]);
    openssl(dir, &ca);
    for (name, usage, alt) in [
        ("server", "serverAuth", "subjectAltName=IP:127.0.0.1\n"),
        (
            "client",
            "clientAuth",
            "subjectAltName=DNS:orders.shop,URI:spiffe://shop/orders
",
        ),
    ] {
        let ext = format!("basicConstraints=CA:FALSE\nextendedKeyUsage={usage}\n{alt}");
        std::fs::write(dir.join(format!("{name}.ext")), ext).unwrap();
        let (key, csr) = (format!("{name}.key"), format!("{name}.csr"));
        let subject = format!("/CN=kavach-{name}");
        let mut req = vec!["req", "-subj", subject.as_str()];
        req.extend(ec);
        req.extend(["-keyout", key.as_str(), "-out", csr.as_str()]);
        openssl(dir, &req);
        let (pem, ext) = (format!("{name}.pem"), format!("{name}.ext"));
        openssl(
            dir,
            &[
                "x509",
                "-req",
                "-in",
                &csr,
                "-CA",
                "ca.pem",
                "-CAkey",
                "ca.key",
                "-CAcreateserial",
                "-days",
                "1",
                "-out",
                &pem,
                "-extfile",
                &ext,
            ],
        );
    }
}

/// Runs `program` with the test's certificates, in the interpreter and
/// natively, and checks what it prints.
fn run_with_certificates(name: &str, program: &str, expected: &str) {
    let dir = std::path::Path::new(env!("CARGO_TARGET_TMPDIR"))
        .join(format!("kavach-{name}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    certificates(&dir);
    let file = dir.join(format!("{name}.kav"));
    std::fs::write(&file, program).unwrap();
    for native in [false, true] {
        let mut cmd = Command::new(env!("CARGO_BIN_EXE_kavach"));
        cmd.arg("run");
        if native {
            cmd.arg("--native");
        }
        let started = std::time::Instant::now();
        let out = cmd.arg(&file).arg(&dir).output().unwrap();
        // A handshake that blocked would wait for a 30-second deadline.
        let took = started.elapsed();
        assert!(took.as_secs() < 15, "native: {native}: {took:?}");
        let said = String::from_utf8_lossy(&out.stderr);
        assert_eq!(
            String::from_utf8_lossy(&out.stdout),
            expected,
            "native: {native}
{said}"
        );
    }
    std::fs::remove_dir_all(&dir).unwrap();
}

#[test]
fn servers_and_clients_prove_who_they_are() {
    let expected = "hello, client from kavach-client [\"orders.shop\"] [\"spiffe://shop/orders\"]
kv
true
refused
server not trusted
S
over tls: hi
true
";
    run_with_certificates("tls", PROGRAM, expected);
}

/// One handler answers HTTP/1.1 on TCP, saying where HTTP/3 is
/// (`alt-svc`), and HTTP/3 on the same port number over QUIC; damaged
/// HTTP/3 requests are answered or their stream ended, malformed headers
/// get 400, and the server goes on (to-do item 11).
const HTTP3: &str = r#"use std.cli
use std.fs
use std.http
use std.http.h3
use std.net

fn hello(r: Request) -> Response {
    http.text(200, `{r.method} {r.path}: {r.body.len()} bytes`)
}

/// `len` bytes made from `seed`.
fn junk(seed: Int, len: Int) -> Bytes {
    let xs: [UInt8] = []
    let s = seed
    for i in 0..len {
        s = (s * 48271) % 2147483647
        xs.push(UInt8(s % 256))
    }
    Bytes(xs)
}

fn ask(address: String, ca: String, method: String, path: String, body: Bytes) -> String ! H3Error uses Net {
    const conn = net.connect_quic(address, ["h3"], roots: ca) catch e => fail H3Error.Network(error: e)
    const reply = try h3.request(conn, [
        Header(name: ":method", value: method),
        Header(name: ":scheme", value: "https"),
        Header(name: ":authority", value: address),
        Header(name: ":path", value: path),
    ], body)
    conn.close()
    `{reply.headers.get(":status") ?? "-"} {reply.body.text() ?? "?"}`
}

/// The status the server answers header block `block` with, sent as is.
fn raw(address: String, ca: String, block: Bytes) -> String ! H3Error uses Net {
    const conn = net.connect_quic(address, ["h3"], roots: ca) catch e => fail H3Error.Network(error: e)
    const s = conn.open_stream(true) catch e => fail H3Error.Network(error: e)
    conn.write_stream(s, h3.frame(1, block), true) catch e => fail H3Error.Network(error: e)
    let got = Bytes([])
    while true {
        got = got + ((conn.read_stream(s) catch e => none) ?? break)
    }
    conn.close()
    const reply = try h3.read_message(got)
    reply.headers.get(":status") ?? "-"
}

fn main() ! Error {
    const dir = cli.args()[0]
    const ca = try fs.read_text(`{dir}/ca.pem`)
    const cert = try fs.read_text(`{dir}/server.pem`)
    const key = try fs.read_text(`{dir}/server.key`)
    const listener = try net.listen("127.0.0.1:0")
    const address = listener.address()
    const port = address.split(":")[1]
    const server = spawn http.serve(listener, hello, cert: cert, key: key, http3: true)
    const page = try http.get(`http://{address}/one`)
    print(page.body.text() ?? "?")
    print((page.header("alt-svc") ?? "") == `h3=":{port}"`)
    print(try ask(address, ca, "GET", "/two", Bytes([])))
    print(try ask(address, ca, "POST", "/three", "hello".bytes()))
    for seed in 1..30 {
        const conn = try net.connect_quic(address, ["h3"], roots: ca)
        const s = try conn.open_stream(true)
        try conn.write_stream(s, junk(seed, seed * 13), true)
        while true {
            const _ = (conn.read_stream(s) catch e => none) ?? break
        }
        conn.close()
    }
    // Malformed headers get 400: a CR and LF in a value, and a name in
    // upper case, written out (a literal name of 4 bytes).
    const good = [
        Header(name: ":method", value: "GET"),
        Header(name: ":scheme", value: "https"),
        Header(name: ":authority", value: address),
        Header(name: ":path", value: "/bad"),
    ]
    print(try raw(address, ca, h3.encode(good + [Header(name: "x-id", value: `7\r\nx-admin: yes`)])))
    print(try raw(address, ca, h3.encode(good) + Bytes([0x24]) + "X-Id".bytes() + Bytes([1, 0x37])))
    print(try ask(address, ca, "GET", "/again", Bytes([])))
}
"#;

#[test]
fn one_handler_answers_http3_beside_tcp() {
    let expected = "GET /one: 0 bytes
true
200 GET /two: 0 bytes
200 POST /three: 5 bytes
400
400
200 GET /again: 0 bytes
";
    run_with_certificates("http3", HTTP3, expected);
}

/// `roots: "system"` (decision 0180): the server's certificate is checked
/// against the system's certificate store instead of the built-in roots.
const SYSTEM_ROOTS: &str = r#"use std.cli
use std.fs
use std.net

fn serve(listener: Listener) ! NetError uses Net {
    while true {
        const conn = try listener.accept()
        try conn.write("hello".bytes())
        conn.close()
    }
}

fn main() ! Error {
    const dir = cli.args()[0]
    const cert = try fs.read_text(`{dir}/server.pem`)
    const key = try fs.read_text(`{dir}/server.key`)
    const listener = try net.listen_tls("127.0.0.1:0", cert, key)
    const _server = spawn serve(listener)
    const said = match net.connect_tls(listener.address(), roots: "system") {
        ok(conn) => {
            conn.close()
            "trusted"
        }
        err(e) => match e {
            NetError.Failed(_address, reason) => if reason.starts_with("roots:") { "store unreadable" } else { "not trusted" }
            _ => `{e}`
        }
    }
    print(said)
}
"#;

/// `SSL_CERT_FILE` stands in for the system's store, so what this machine
/// trusts decides nothing: the test's own authority there is trusted,
/// another authority's file is read and the server refused, and a
/// missing file is a store that can't be read. With the machine's real
/// store, a server signed by an authority made a moment ago is refused.
#[test]
fn system_roots_trust_what_the_store_holds() {
    let dir = Path::new(env!("CARGO_TARGET_TMPDIR"))
        .join(format!("kavach-system-roots-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    certificates(&dir);
    let other = ["req", "-x509", "-days", "1", "-subj", "/CN=Another CA"];
    let ec = [
        "-newkey",
        "ec",
        "-pkeyopt",
        "ec_paramgen_curve:P-256",
        "-nodes",
    ];
    let files = ["-keyout", "other.key", "-out", "other.pem"];
    openssl(&dir, &[&other[..], &ec[..], &files[..]].concat());
    let file = dir.join("system_roots.kav");
    std::fs::write(&file, SYSTEM_ROOTS).unwrap();
    for (store, expected) in [
        (Some("ca.pem"), "trusted"),
        (Some("other.pem"), "not trusted"),
        (Some("missing.pem"), "store unreadable"),
        // The machine's own store, whatever it holds or lacks.
        (None, "not trusted or store unreadable"),
    ] {
        for native in [false, true] {
            let mut cmd = Command::new(env!("CARGO_BIN_EXE_kavach"));
            cmd.arg("run");
            if native {
                cmd.arg("--native");
            }
            cmd.env_remove("SSL_CERT_FILE").env_remove("SSL_CERT_DIR");
            if let Some(name) = store {
                cmd.env("SSL_CERT_FILE", dir.join(name));
            }
            let out = cmd.arg(&file).arg(&dir).output().unwrap();
            let said = String::from_utf8_lossy(&out.stdout);
            let said = said.trim_end();
            assert!(
                !said.is_empty() && expected.split(" or ").any(|e| e == said),
                "store {store:?}, native: {native}: {said}\n{}",
                String::from_utf8_lossy(&out.stderr)
            );
        }
    }
    std::fs::remove_dir_all(&dir).unwrap();
}
