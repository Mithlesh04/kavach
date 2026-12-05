// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! A `Client` remembers where a server says it speaks HTTP/3 (spec 14.11,
//! *A client that remembers*): server A answers over TLS on TCP and
//! names server B's port in `alt-svc`, so the client's next requests go
//! to B over HTTP/3, any method with headers and a body. Copies share
//! what was learned; a new client knows nothing; `clear` and an
//! alternative on another host forget it; and an alternative whose
//! certificate isn't valid (server C) is forgotten and the request sent
//! over TCP. Everything runs on 127.0.0.1, with certificates made for
//! the test.

#[path = "common/certs.rs"]
mod certs;

const PROGRAM: &str = r#"use std.cli
use std.fs
use std.http
use std.net

/// Server A: over TCP only, naming B (or C, for `/dead`) as its HTTP/3.
fn from_a(r: Request, b: String, c: String) -> Response {
    const port = if r.path == "/dead" { c } else { b }
    Response(status: 200, headers: [Header(name: "alt-svc", value: `h3=":{port}"`)], body: `A {r.method} {r.path}`.bytes())
}

/// Server B, reached over HTTP/3.
fn from_b(r: Request) -> Response {
    if r.path == "/clear" {
        return Response(status: 200, headers: [Header(name: "alt-svc", value: "clear")], body: "B clear".bytes())
    }
    if r.path == "/other" {
        return Response(status: 200, headers: [Header(name: "alt-svc", value: `h3="other.example:443"`)], body: "B other".bytes())
    }
    http.text(200, `B {r.method} {r.path} {r.body.len()} {r.header("x-id") ?? "-"}`)
}

fn said(r: Response) -> String {
    `{r.status} {r.body.text() ?? "?"}`
}

fn main() ! Error {
    const dir = cli.args()[0]
    const ca = try fs.read_text(`{dir}/ca.pem`)
    const cert = try fs.read_text(`{dir}/server.pem`)
    const key = try fs.read_text(`{dir}/server.key`)
    // C proves itself with a certificate not made for 127.0.0.1.
    const wrong = try fs.read_text(`{dir}/client.pem`)
    const wrong_key = try fs.read_text(`{dir}/client.key`)
    const b_listener = try net.listen("127.0.0.1:0")
    const b = b_listener.address().split(":")[1]
    const _b = spawn http.serve(b_listener, from_b, cert: cert, key: key, http3: true)
    const c_listener = try net.listen("127.0.0.1:0")
    const c = c_listener.address().split(":")[1]
    const _c = spawn http.serve(c_listener, r => http.text(200, `C {r.path}`), cert: wrong, key: wrong_key, http3: true)
    const a_listener = try net.listen_tls("127.0.0.1:0", cert, key, protocols: ["h2", "http/1.1"])
    const a = a_listener.address()
    const _a = spawn http.serve(a_listener, r => from_a(r, b, c))

    const web = http.new_client(roots: ca)
    print(said(try web.get(`https://{a}/one`)))
    print(said(try web.get(`https://{a}/two`)))
    const copy = web
    print(said(try copy.post(`https://{a}/three`, "hello".bytes())))
    print(said(try web.request("PUT", `https://{a}/four`, headers: [Header(name: "X-Id", value: "7")], body: "hi".bytes())))
    print(said(try web.get(`https://{a}/clear`)))
    print(said(try web.get(`https://{a}/five`)))
    print(said(try web.get(`https://{a}/other`)))
    print(said(try web.get(`https://{a}/six`)))
    const lost = http.new_client(roots: ca)
    print(said(try lost.get(`https://{a}/dead`)))
    print(said(try lost.get(`https://{a}/seven`)))
    print(said(try lost.get(`https://{a}/eight`)))
}
"#;

#[test]
fn a_client_remembers_where_http3_is() {
    let expected = "200 A GET /one
200 B GET /two 0 -
200 B POST /three 5 -
200 B PUT /four 2 7
200 B clear
200 A GET /five
200 B other
200 A GET /six
200 A GET /dead
200 A GET /seven
200 B GET /eight 0 -
";
    certs::run_with_certificates("http-client", PROGRAM, expected);
}
