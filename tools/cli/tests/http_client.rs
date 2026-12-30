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
//! over TCP. And `http.request` over HTTP/2, `http.get3`, sessions and
//! `wss://` trust `roots:`; large answers, and large HTTP/2 bodies either
//! way, are read in linear time. Everything runs on 127.0.0.1, with
//! certificates made for the test.

#[path = "common/certs.rs"]
mod certs;

const PROGRAM: &str = r#"use std.cli
use std.fs
use std.http
use std.net
use std.time

/// Server A: over TCP only, naming B (or C, for `/dead`, or the port
/// nobody answers on, for `/silent`) as its HTTP/3.
fn from_a(r: Request, b: String, c: String, silent: String) -> Response {
    const port = match r.path {
        "/dead" => c,
        "/silent" => silent,
        _ => b,
    }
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
    const b_listener = try listen_both()
    const b = b_listener.address().split(":")[1]
    const _b = spawn http.serve(b_listener, from_b, cert: cert, key: key, http3: true)
    const c_listener = try listen_both()
    const c = c_listener.address().split(":")[1]
    const _c = spawn http.serve(c_listener, r => http.text(200, `C {r.path}`), cert: wrong, key: wrong_key, http3: true)
    const a_listener = try net.listen_tls("127.0.0.1:0", cert, key, protocols: ["h2", "http/1.1"])
    const a = a_listener.address()
    const mute = try net.bind("127.0.0.1:0")
    const silent = mute.address().split(":")[1]
    const _a = spawn http.serve(a_listener, r => from_a(r, b, c, silent))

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
    // `connect_timeout` holds for HTTP/3 too (14.11.11): TCP takes over
    // long before the network's own 30 seconds.
    const quick = http.new_client(limits: FetchLimits(connect_timeout: 2.seconds), roots: ca)
    print(said(try quick.get(`https://{a}/silent`)))
    const began = time.monotonic_ms()
    print(said(try quick.get(`https://{a}/nine`)), time.monotonic_ms() - began < 20_000)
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
200 A GET /silent
200 A GET /nine true
";
    certs::run_with_certificates("http-client", PROGRAM, expected);
}

/// `http.request` over HTTP/2, `http.get3`, a session (`http.open`) and a
/// `wss://` WebSocket trust a private authority's certificates given as
/// `roots:` (spec 14.11), and nothing else; and
/// large answers come whole in time in proportion to their size: 8 MB
/// over HTTP/2 and HTTP/3 in frames of 1 KB, and in one WebSocket message.
const TRUSTED: &str = r#"use std.cli
use std.fs
use std.http
use std.net
use std.time

/// `/big`: the file `big`, sent as it is read in pieces of 1 KB, each a
/// frame of its own; anything else: hello.
fn answer(r: Request, big: String) -> Response uses Fs, Net {
    if r.path == "/big" {
        const pieces = fs.chunks(big, 1_024) catch _ => return http.text(404, "none")
        return Response(status: 200, headers: [], body: Bytes([]), stream: pieces)
    }
    http.text(200, `hello at {r.path}`)
}

/// What an error was: an untrusted certificate fails as a network error.
fn kind(e: HttpError) -> String {
    match e {
        HttpError.Network(_) => "network error",
        _ => `{e}`,
    }
}

/// HTTP/1.1 on TLS: `/ws` a WebSocket that says one thing, else hello.
fn over_tls(r: Request) -> Response {
    if r.path == "/ws" {
        return http.websocket(r, s => try s.send_text("over wss"))
    }
    http.text(200, `hello at {r.path}`)
}

/// What a session to `url`, trusting `roots`, was answered at `/one`.
fn session_says(url: String, roots: String) -> String uses Net {
    const s = http.open(url, roots: roots) catch e => return kind(e)
    const r = s.get("/one") catch e => return kind(e)
    `{r.status} {r.body.text() ?? "?"}`
}

/// What a WebSocket to `url`, trusting `roots`, received first.
fn socket_says(url: String, roots: String) -> String uses Net {
    const ws = http.websocket_connect(url, roots: roots) catch e => return kind(e)
    const m = ws.receive() catch e => return `{e}`
    ws.close()
    match m ?? WsMessage.Binary(data: Bytes([])) {
        WsMessage.Text(text) => text,
        WsMessage.Binary(_) => "?",
    }
}

/// How `r`'s body compares with `whole`, and whether it came in 20 s.
fn came(r: Response, whole: Bytes, started: Int) -> String {
    const quick = time.monotonic_ms() - started < 20_000
    `{r.status}, {r.body.len()} bytes, whole: {r.body == whole}, quick: {quick}`
}

fn main() ! Error {
    const dir = cli.args()[0]
    const ca = try fs.read_text(`{dir}/ca.pem`)
    const cert = try fs.read_text(`{dir}/server.pem`)
    const key = try fs.read_text(`{dir}/server.key`)
    const big = `{dir}/big.bin`
    const whole = "0123456789abcdef".repeat(524_288).bytes()
    try fs.write_bytes(big, whole)
    // HTTP/2 alone on TLS; HTTP/1.1 beside HTTP/3 on another port.
    const h2 = try net.listen_tls("127.0.0.1:0", cert, key, protocols: ["h2"])
    const _h2 = spawn http.serve(h2, r => answer(r, big))
    const h3 = try listen_both()
    const _h3 = spawn http.serve(h3, r => answer(r, big), cert: cert, key: key, http3: true)
    const ws = try net.listen("127.0.0.1:0")
    const _ws = spawn http.serve(ws, r => http.websocket(r, s => try s.send_bytes(whole)))
    const two = `https://{h2.address()}/two`
    const three = `https://{h3.address()}/three`

    const r2 = try http.request("GET", two, roots: ca)
    print(`HTTP/2: {r2.status} {r2.body.text() ?? "?"}`)
    const plain2 = match http.request("GET", two) {
        ok(_) => "answered",
        err(e) => kind(e),
    }
    print(`HTTP/2 without roots: {plain2}`)
    const r3 = try http.get3(three, roots: ca)
    print(`HTTP/3: {r3.status} {r3.body.text() ?? "?"}`)
    const plain3 = match http.get3(three) {
        ok(_) => "answered",
        err(e) => kind(e),
    }
    print(`HTTP/3 without roots: {plain3}`)
    const one = try net.listen_tls("127.0.0.1:0", cert, key, protocols: ["http/1.1"])
    const _one = spawn http.serve(one, over_tls)
    print(`session: {session_says(`https://{one.address()}`, ca)}`)
    print(`session without roots: {session_says(`https://{one.address()}`, "")}`)
    print(`wss: {socket_says(`wss://{one.address()}/ws`, ca)}`)
    print(`wss without roots: {socket_says(`wss://{one.address()}/ws`, "")}`)

    let started = time.monotonic_ms()
    const large2 = try http.request("GET", `https://{h2.address()}/big`, roots: ca)
    print(`large over HTTP/2: {came(large2, whole, started)}`)
    started = time.monotonic_ms()
    const large3 = try http.get3(`https://{h3.address()}/big`, roots: ca)
    print(`large over HTTP/3: {came(large3, whole, started)}`)
    started = time.monotonic_ms()
    const socket = try http.websocket_connect(`ws://{ws.address()}/`)
    const message = (try socket.receive()) ?? WsMessage.Text(text: "closed")
    socket.close()
    const got = match message {
        WsMessage.Binary(data) => data,
        WsMessage.Text(_) => Bytes([]),
    }
    const quick = time.monotonic_ms() - started < 20_000
    print(`large WebSocket message: {got.len()} bytes, whole: {got == whole}, quick: {quick}`)
}
"#;

#[test]
fn http2_and_http3_trust_roots_and_large_answers_come_quickly() {
    let expected = "HTTP/2: 200 hello at /two
HTTP/2 without roots: network error
HTTP/3: 200 hello at /three
HTTP/3 without roots: network error
session: 200 hello at /one
session without roots: network error
wss: over wss
wss without roots: network error
large over HTTP/2: 200, 8388608 bytes, whole: true, quick: true
large over HTTP/3: 200, 8388608 bytes, whole: true, quick: true
large WebSocket message: 8388608 bytes, whole: true, quick: true
";
    certs::run_with_certificates("http-trusted", TRUSTED, expected);
}

/// Large HTTP/2 bodies come whole (spec 14.11), however many frames they
/// come in: 2 MB in DATA frames of 4 KB to `http.serve`, from an
/// `H2Client` to a server reading with `h2.next`, and back in frames of
/// 4 KB; plain TCP, so no TLS. And in time in proportion to their size:
/// 48 MB in frames of 16 KB through the reader they share, which took
/// about 20 s in the interpreter when each frame was joined to what came
/// before, and under 4 s now (35 ms natively). (End to end, the
/// interpreter's sender takes about 2 ms a frame, so it shows little.)
const LARGE_H2: &str = r#"use std.http
use std.http.h2
use std.http.h2.wire
use std.http.hpack
use std.net
use std.time

/// Says how much came, and whether it was `whole`.
fn measured(body: Bytes, whole: Bytes) -> String {
    `{body.len()} bytes, whole: {body == whole}`
}

/// A request's headers, with `method`.
fn headers(method: String) -> [Header] {
    [
        Header(name: ":method", value: method),
        Header(name: ":scheme", value: "http"),
        Header(name: ":authority", value: "localhost"),
        Header(name: ":path", value: "/"),
    ]
}

/// Sends `whole` on `stream` in DATA frames of 4 KB, ending the stream.
fn send_in_pieces(link: Link, stream: Int, whole: Bytes) -> Link ! H2Error uses Net {
    let l = link
    let at = 0
    while at < whole.len() {
        const end = (at + 4_096).min(whole.len())
        l = try h2.send_data(l, stream, whole[at:end], end == whole.len())
        at = end
    }
    l
}

/// A server of its own: reads one request with `h2.next`, then answers
/// it with `whole` in frames of 4 KB; says how the request's body came
/// once the client has closed the connection.
fn by_hand(listener: Listener, whole: Bytes) -> String ! Error uses Net {
    const conn = try listener.accept()
    const next = try h2.next(try h2.accept(conn, Bytes([])))
    const m = next.message ?? fail H2Error.Protocol(reason: "no request")
    const link = try h2.send_headers(next.link, m.stream, [Header(name: ":status", value: "200")])
    const _ = try send_in_pieces(link, m.stream, whole)
    drain(conn)
    measured(m.body, whole)
}

/// Reads `conn` until the other side closes it.
fn drain(conn: Connection) uses Net {
    while (conn.read() catch _ => none) != none {}
}

/// `whole` through the HTTP/2 reader itself, in DATA frames of 16 KB,
/// with `keep_bodies` after each frame as the readers call it.
fn through_the_reader(whole: Bytes) -> String ! Error uses Net {
    const listener = try net.listen("127.0.0.1:0")
    const conn = try net.connect(listener.address())
    // The reader's window updates go here.
    const _draining = spawn drain(try listener.accept())
    const started = time.monotonic_ms()
    let l = wire.start(conn, Bytes([]))
    const head = hpack.encode([Header(name: ":status", value: "200")])
    l = try wire.handle(l, wire.Frame(kind: 1, flags: 4, stream: 1, payload: head))
    let at = 0
    while at < whole.len() {
        const end = (at + 16_384).min(whole.len())
        const last = if end == whole.len() { 1 } else { 0 }
        l = try wire.handle(l, wire.Frame(kind: 0, flags: last, stream: 1, payload: whole[at:end]))
        wire.keep_bodies(l)
        at = end
    }
    const quick = time.monotonic_ms() - started < 10_000
    conn.close()
    `{measured(l.done[0].body, whole)}, quick: {quick}`
}

fn main() ! Error {
    // Repeating only every 1,021 bytes, so a frame out of order shows.
    const unit = "0123456789".repeat(102) + "x"
    const whole = unit.repeat(2_055).bytes()[:2_097_152]
    const served = try net.listen("127.0.0.1:0")
    const _served = spawn http.serve(served, r => http.text(200, measured(r.body, whole)))
    let link = try h2.begin(try net.connect(served.address()), headers("POST"))
    link = try send_in_pieces(link, 1, whole)
    let answer = Bytes([])
    while true {
        const p = try h2.pull(link)
        link = p.link
        answer += p.data
        if p.ended {
            break
        }
    }
    print(`to http.serve: {answer.text() ?? "?"}`)

    const own = try net.listen("127.0.0.1:0")
    const reading = spawn by_hand(own, whole)
    const c = try h2.connect(try net.connect(own.address()))
    const back = try c.request(headers("PUT"), whole)
    c.close()
    print(`to h2.next: {try reading.wait()}`)
    print(`to an H2Client: {measured(back.body, whole)}`)
    const big = unit.repeat(49_297).bytes()[:50_331_648]
    print(`through the reader: {try through_the_reader(big)}`)
}
"#;

#[test]
fn large_http2_bodies_come_whole_and_quickly() {
    let expected = "to http.serve: 2097152 bytes, whole: true
to h2.next: 2097152 bytes, whole: true
to an H2Client: 2097152 bytes, whole: true
through the reader: 50331648 bytes, whole: true, quick: true
";
    certs::run_with_certificates("http2-large", LARGE_H2, expected);
}
