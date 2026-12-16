// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! What `std.http` does the same over HTTP/2 and HTTP/3 as over HTTP/1.1
//! (spec 14.11): a client's cookie jar, with two cookies set in one
//! answer; its progress, up and down; a response's pieces made over time,
//! compressed as they go; and pieces that fail, which cut the response
//! off. Everything runs on 127.0.0.1, over TLS and QUIC, with
//! certificates made for the test (`common/certs.rs`).

#[path = "common/certs.rs"]
mod certs;

const PROGRAM: &str = r#"use std.cli
use std.fs
use std.http
use std.net

fn answers(r: Request) -> Response uses Net {
    if r.path == "/login" {
        return Response(status: 200, headers: [
            Header(name: "set-cookie", value: "a=1; Secure; Path=/; Expires=Fri, 04 Nov 2050 09:05:30 GMT"),
            Header(name: "set-cookie", value: "b=2; Secure; Path=/"),
        ], body: Bytes([]))
    }
    if r.path == "/echo" {
        return Response(status: 200, headers: [], body: r.body)
    }
    if r.path == "/pieces" or r.path == "/broken" {
        const made = Shared(0)
        const pieces = http.pieces(() => {
            const n = made.update(n => n + 1)
            if n == 3 {
                if r.path == "/broken" {
                    fail NetError.Failed(address: "", reason: "the source broke")
                }
                return none
            }
            `piece {n}, `.bytes()
        })
        return http.compressed(r, Response(status: 200, headers: [Header(name: "content-type", value: "text/plain")], body: Bytes([]), stream: pieces))
    }
    http.text(200, `cookies: {r.header("cookie") ?? "none"}`)
}

fn main() ! Error {
    const dir = cli.args()[0]
    const ca = try fs.read_text(`{dir}/ca.pem`)
    const cert = try fs.read_text(`{dir}/server.pem`)
    const key = try fs.read_text(`{dir}/server.key`)
    const two = try net.listen_tls("127.0.0.1:0", cert, key, protocols: ["h2"])
    const _two = spawn http.serve(two, answers)
    const at = `https://{two.address()}`
    const over_two = http.new_client(roots: ca, jar: http.cookie_jar())
    try story("HTTP/2", over_two, at)
    print(`HTTP/2: {match over_two.get(`{at}/broken`) { ok(_) => "whole", err(_) => "cut off" }}, then {(try over_two.get(at)).status}`)
    // The first answer says where HTTP/3 is, and the client moves there.
    const three = try net.listen("127.0.0.1:0")
    const _three = spawn http.serve(three, answers, cert: cert, key: key, http3: true)
    const port = three.address().split(":")[1]
    const said = Header(name: "alt-svc", value: `h3=":{port}"`)
    const front = try net.listen_tls("127.0.0.1:0", cert, key, protocols: ["http/1.1"])
    const _front = spawn http.serve(front, r => Response(status: 200, headers: [said], body: "over TCP".bytes()))
    const web = http.new_client(roots: ca, jar: http.cookie_jar())
    const first = try web.get(`https://{front.address()}`)
    print(`then HTTP/3: {first.body.text() ?? "?"}`)
    // A client whose HTTP/3 request fails goes back to TCP, once.
    const again = web.get(`https://{front.address()}/broken`) catch _ => Response(status: 0, headers: [], body: Bytes([]))
    print(`HTTP/3 cut off: {again.status}`)
    const _ = try web.get(`https://{front.address()}`)
    try story("HTTP/3", web, `https://{front.address()}`)
}

/// Cookies, progress and pieces, as `web` sees them from the server `at`.
fn story(name: String, web: Client, at: String) ! HttpError uses Net, Console {
    const _ = try web.get(`{at}/login`)
    print(`{name}: {(try web.get(at)).body.text() ?? "?"}`)
    const last = Shared(FetchProgress())
    const hear: fn(FetchProgress) = p => {
        const _ = last.update(_ => p)
    }
    const back = try web.request("POST", `{at}/echo`, body: "x".repeat(150_000).bytes(), on_progress: hear)
    const p = last.get()
    print(`{name}: {back.body.len()} back, sent {p.sent} of {p.to_send ?? 0}, received {p.received >= 150_000}`)
    print(`{name}: {(try web.get(`{at}/pieces`)).body.text() ?? "?"}`)
}
"#;

#[test]
fn cookies_progress_and_pieces_over_http2_and_http3() {
    let expected = "HTTP/2: cookies: a=1; b=2
HTTP/2: 150000 back, sent 150000 of 150000, received true
HTTP/2: piece 1, piece 2, 
HTTP/2: cut off, then 200
then HTTP/3: over TCP
HTTP/3 cut off: 0
HTTP/3: cookies: a=1; b=2
HTTP/3: 150000 back, sent 150000 of 150000, received true
HTTP/3: piece 1, piece 2, 
";
    certs::run_with_certificates("http-over-tls", PROGRAM, expected);
}
