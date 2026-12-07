// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! Serving HTTP/3, the rest (spec 14.11), against a real server over
//! QUIC on 127.0.0.1: a body past `buffered_body` read by its handler a
//! piece at a time, other frames left out; the handlers of a client that
//! leaves cancelled; several requests on one client connection; and
//! `h3.request` holding an answer to the default `FetchLimits`. QUIC
//! always runs over TLS, so these run with certificates made for the test
//! (`common/certs.rs`).

#[path = "common/certs.rs"]
mod certs;

const PROGRAM: &str = r#"use std.cli
use std.fs
use std.http
use std.http.h3
use std.net
use std.time

/// The body's size, read whole and piece by piece; `/slow` waits long,
/// `/skip` reads nothing, and `/long` answers a header of 70,000 bytes.
fn answers(r: Request) -> Response uses Net, Clock {
    if r.path == "/slow" {
        time.sleep(30.seconds)
        return http.text(200, "late")
    }
    if r.path == "/skip" {
        return http.text(200, "skipped")
    }
    if r.path == "/long" {
        return Response(status: 200, headers: [Header(name: "x-long", value: "a".repeat(70_000))], body: Bytes([]))
    }
    let total = 0
    while true {
        const piece = r.read_body() catch e => return http.text(400, "cut off")
        total += (piece ?? break).len()
    }
    http.text(200, `{r.path}: whole {r.body.len()}, read {total}`)
}

/// The headers of a request for `path`, with `extra` after them.
fn asking(method: String, address: String, path: String, extra: [Header]) -> [Header] {
    [
        Header(name: ":method", value: method),
        Header(name: ":scheme", value: "https"),
        Header(name: ":authority", value: address),
        Header(name: ":path", value: path),
    ] + extra
}

/// What the server answers on a new stream of `conn` after `sent` is
/// written on it and the stream ended.
fn send(conn: Connection, sent: Bytes) -> String uses Net {
    const s = conn.open_stream(true) catch e => return "closed"
    conn.write_stream(s, sent, true) catch e => return "closed"
    let got = Bytes([])
    while true {
        got = got + ((conn.read_stream(s) catch e => none) ?? break)
    }
    const reply = h3.read_message(got) catch e => return "closed"
    `{reply.headers.get(":status") ?? "-"} {reply.body.text() ?? "?"}`
}

/// The status of `GET /` on a new connection to `address`.
fn status(address: String, ca: String) -> String uses Net {
    const conn = net.connect_quic(address, ["h3"], roots: ca) catch e => return "closed"
    const reply = h3.request(conn, asking("GET", address, "/", []), Bytes([])) catch e => {
        conn.close()
        return `{e}`
    }
    conn.close()
    reply.headers.get(":status") ?? "-"
}

fn main() ! Error {
    const dir = cli.args()[0]
    const ca = try fs.read_text(`{dir}/ca.pem`)
    const cert = try fs.read_text(`{dir}/server.pem`)
    const key = try fs.read_text(`{dir}/server.key`)
    const listener = try net.listen("127.0.0.1:0")
    const limits = ServeLimits(buffered_body: 100, max_body_bytes: 5_000)
    const _server = spawn http.serve(listener, answers, limits: limits, cert: cert, key: key, http3: true)
    const at = listener.address()

    // Bodies, on one connection.
    const conn = try net.connect_quic(at, ["h3"], roots: ca)
    const large = h3.frame(1, h3.encode(asking("POST", at, "/upload", [Header(name: "content-length", value: "1000")])))
    const pieces = h3.frame(0, "a".repeat(300).bytes()) + h3.frame(33, "grease".bytes()) + h3.frame(0, "b".repeat(700).bytes())
    print(`large: {send(conn, large + pieces)}`)
    const small = h3.frame(1, h3.encode(asking("POST", at, "/small", [Header(name: "content-length", value: "50")])))
    print(`small: {send(conn, small + h3.frame(0, "c".repeat(50).bytes()))}`)
    print(`cut off: {send(conn, large + h3.frame(0, "d".repeat(500).bytes()))}`)
    const huge = h3.frame(1, h3.encode(asking("POST", at, "/huge", [Header(name: "content-length", value: "6000")])))
    print(`too large: {send(conn, huge)}`)
    const skip = h3.frame(1, h3.encode(asking("POST", at, "/skip", [Header(name: "content-length", value: "1000")])))
    print(`not read: {send(conn, skip + pieces)}`)
    print(`then: {send(conn, small + h3.frame(0, "e".repeat(50).bytes()))}`)
    conn.close()

    // Several requests on one connection, one after another and at once.
    const shared = try net.connect_quic(at, ["h3"], roots: ca)
    for path in ["/one", "/two"] {
        const reply = try h3.request(shared, asking("GET", at, path, []), Bytes([]))
        print(`{reply.headers.get(":status") ?? "-"} {reply.body.text() ?? "?"}`)
    }
    const three = spawn h3.request(shared, asking("GET", at, "/three", []), Bytes([]))
    const four = spawn h3.request(shared, asking("GET", at, "/four", []), Bytes([]))
    print((try three.wait()).body.text() ?? "?")
    print((try four.wait()).body.text() ?? "?")
    // An answer past the default `max_header_bytes`.
    match h3.request(shared, asking("GET", at, "/long", []), Bytes([])) {
        ok(r) => print(r.headers.get(":status") ?? "-"),
        err(e) => print(e),
    }
    shared.close()

    // A client that leaves: its handler is cancelled, and no longer
    // counts toward `max_in_flight`.
    const lone = try net.listen("127.0.0.1:0")
    const _lone = spawn http.serve(lone, answers, limits: ServeLimits(max_in_flight: 1), cert: cert, key: key, http3: true)
    const by = lone.address()
    const leaving = try net.connect_quic(by, ["h3"], roots: ca)
    const s = try leaving.open_stream(true)
    try leaving.write_stream(s, h3.frame(1, h3.encode(asking("GET", by, "/slow", []))), true)
    let waiting = "-"
    for _ in 0..50 {
        waiting = status(by, ca)
        if waiting == "503" {
            break
        }
        time.sleep(100.ms)
    }
    print(`while it waits: {waiting}`)
    leaving.close()
    let after = "-"
    for _ in 0..50 {
        after = status(by, ca)
        if after == "200" {
            break
        }
        time.sleep(100.ms)
    }
    print(`after the client left: {after}`)
}
"#;

/// A large body read piece by piece, with a frame of another type among
/// its DATA frames; a small one read whole; one cut off before its
/// `content-length` fails the handler's read; one past `max_body_bytes`
/// by its `content-length` gets 413; one the handler doesn't read leaves
/// the connection's next request answered. Then four requests share one
/// connection, an answer past the default `max_header_bytes` fails, and a
/// handler whose client left is cancelled.
#[test]
fn http3_serving_reads_bodies_and_watches_its_clients() {
    let expected = "large: 200 /upload: whole 0, read 1000
small: 200 /small: whole 50, read 0
cut off: 400 cut off
too large: 413 Content Too Large
not read: 200 skipped
then: 200 /small: whole 50, read 0
200 /one: whole 0, read 0
200 /two: whole 0, read 0
/three: whole 0, read 0
/four: whole 0, read 0
Protocol(reason: \"the response is past max_header_bytes (65536)\")
while it waits: 503
after the client left: 200
";
    certs::run_with_certificates("http3-serving", PROGRAM, expected);
}
