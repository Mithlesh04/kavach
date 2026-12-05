// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! HTTP/3's limits (spec 14.11), against a real server over QUIC on
//! 127.0.0.1: `http.serve` holds each HTTP/3 client to its `ServeLimits`
//! as it holds an HTTP/1.1 one, and a client holds each HTTP/3 answer to
//! its `FetchLimits` as `http.get3` does. QUIC always runs over TLS, so
//! these run with certificates made for the test (`common/certs.rs`).

#[path = "common/certs.rs"]
mod certs;

/// What the requests and answers of both programs share.
const SHARED: &str = r#"use std.cli
use std.fs
use std.http
use std.http.h3
use std.net

/// 500 bytes at `/big`, a header of 2,000 bytes at `/long`, and the size
/// of the request's body anywhere else.
fn answers(r: Request) -> Response {
    if r.path == "/long" {
        return Response(status: 200, headers: [Header(name: "x-long", value: "a".repeat(2_000))], body: Bytes([]))
    }
    if r.path == "/big" {
        return http.text(200, "x".repeat(500))
    }
    http.text(200, `got {r.body.len()} bytes`)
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
"#;

/// Requests past each limit, written as frames on a stream of their own.
const SERVE_LIMITS: &str = r#"
/// What the server answers on a new stream after `sent` is written on it,
/// and the stream ended when `end`: the status, with `retry-after` when
/// the answer has one; or `closed` when the connection ended first.
fn answer(address: String, ca: String, sent: Bytes, end: Bool) -> String uses Net {
    const conn = net.connect_quic(address, ["h3"], roots: ca) catch e => return "closed"
    const s = conn.open_stream(true) catch e => return "closed"
    conn.write_stream(s, sent, end) catch e => {}
    let got = Bytes([])
    while true {
        got = got + ((conn.read_stream(s) catch e => none) ?? break)
    }
    conn.close()
    const reply = h3.read_message(got) catch e => return "closed"
    const status = reply.headers.get(":status") ?? "closed"
    if let after = reply.headers.get("retry-after") { `{status}, retry-after {after}` } else { status }
}

fn main() ! Error {
    const dir = cli.args()[0]
    const ca = try fs.read_text(`{dir}/ca.pem`)
    const cert = try fs.read_text(`{dir}/server.pem`)
    const key = try fs.read_text(`{dir}/server.key`)
    // Three servers, each HTTP/1.1 on TCP and HTTP/3 on QUIC.
    const limits = ServeLimits(max_header_bytes: 200, max_body_bytes: 10, header_timeout: 300.ms, idle_timeout: 300.ms)
    const listener = try net.listen("127.0.0.1:0")
    const _server = spawn http.serve(listener, answers, limits: limits, cert: cert, key: key, http3: true)
    const full = try net.listen("127.0.0.1:0")
    const _full = spawn http.serve(full, answers, limits: ServeLimits(max_in_flight: 0, retry_after: 7), cert: cert, key: key, http3: true)
    const crowded = try net.listen("127.0.0.1:0")
    const _crowded = spawn http.serve(crowded, answers, limits: ServeLimits(max_connections: 0), cert: cert, key: key, http3: true)
    const at = listener.address()
    const long = h3.frame(1, h3.encode(asking("GET", at, "/", [Header(name: "x-long", value: "a".repeat(300))])))
    print(`long headers: {answer(at, ca, long, true)}`)
    const post = h3.frame(1, h3.encode(asking("POST", at, "/", [])))
    print(`too large: {answer(at, ca, post + h3.frame(0, "x".repeat(50).bytes()), true)}`)
    print(`too slow: {answer(at, ca, post, false)}`)
    print(`fits: {answer(at, ca, post + h3.frame(0, "hello".bytes()), true)}`)
    print(`busy: {answer(full.address(), ca, post, true)}`)
    print(`crowded: {answer(crowded.address(), ca, post, true)}`)

    // A connection with no request open for `idle_timeout` is closed.
    const conn = try net.connect_quic(at, ["h3"], roots: ca)
    const reply = try h3.request(conn, asking("GET", at, "/", []), Bytes([]))
    print(`answer before idling: {reply.headers.get(":status") ?? "-"}`)
    // Far longer than `idle_timeout`, and shorter than the default 5 s.
    const closed = match conn.accept_stream().timeout(3.seconds) {
        ok(s) => s == none,
        err(e) => match e {
            NetError.TimedOut(_) => false,
            _ => true,
        },
    }
    conn.close()
    print(`closed while idle: {closed}`)
}
"#;

/// Over HTTP/3, headers past `max_header_bytes` get 431, a body past
/// `max_body_bytes` 413, a request that comes too slowly 408; past
/// `max_in_flight` a request gets 503 with `retry-after`, past
/// `max_connections` a connection is closed, and an idle one is closed
/// after `idle_timeout`.
#[test]
fn http3_serve_limits_refuse_what_is_too_much() {
    let expected = "long headers: 431
too large: 413
too slow: 408
fits: 200
busy: 503, retry-after 7
crowded: closed
answer before idling: 200
closed while idle: true
";
    let program = format!("{SHARED}{SERVE_LIMITS}");
    certs::run_with_certificates("http3-serve-limits", &program, expected);
}

/// Answers past a client's limits, from the same server.
const FETCH_LIMITS: &str = r#"
/// `GET path` on a new connection, its answer held to `limits`.
fn fetch(address: String, ca: String, path: String, limits: FetchLimits) -> String uses Net {
    const conn = net.connect_quic(address, ["h3"], roots: ca) catch e => return `{e}`
    const reply = h3.request_within(conn, asking("GET", address, path, []), Bytes([]), limits) catch e => {
        conn.close()
        return `{e}`
    }
    conn.close()
    `{reply.headers.get(":status") ?? "-"}, {reply.body.len()} bytes`
}

fn main() ! Error {
    const dir = cli.args()[0]
    const ca = try fs.read_text(`{dir}/ca.pem`)
    const cert = try fs.read_text(`{dir}/server.pem`)
    const key = try fs.read_text(`{dir}/server.key`)
    const listener = try net.listen("127.0.0.1:0")
    const _server = spawn http.serve(listener, answers, cert: cert, key: key, http3: true)
    const at = listener.address()
    print(`fits: {fetch(at, ca, "/big", FetchLimits(max_body_bytes: 1_000))}`)
    print(`body: {fetch(at, ca, "/big", FetchLimits(max_body_bytes: 100))}`)
    print(`headers: {fetch(at, ca, "/long", FetchLimits(max_header_bytes: 1_000))}`)
}
"#;

/// An HTTP/3 answer is held to `FetchLimits` as it comes, as `http.get3`
/// holds it: a body past `max_body_bytes`, or headers past
/// `max_header_bytes`, fails with `TooLarge` naming the field.
#[test]
fn http3_answers_past_the_fetch_limits_fail() {
    let expected = "fits: 200, 500 bytes
body: TooLarge(field: \"max_body_bytes\", limit: 100)
headers: TooLarge(field: \"max_header_bytes\", limit: 1000)
";
    let program = format!("{SHARED}{FETCH_LIMITS}");
    certs::run_with_certificates("http3-fetch-limits", &program, expected);
}
