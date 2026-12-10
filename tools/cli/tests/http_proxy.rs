// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! An `https://` request through a proxy goes through a tunnel (spec
//! 14.11.11, *Proxies*): the client asks the proxy for `CONNECT`, then
//! speaks TLS with the server through it, the server's certificate
//! checked as without a proxy. The proxy here is a Kavach program that
//! relays bytes and sees only where the client connects. Everything
//! runs on 127.0.0.1, with certificates made for the test.

#[path = "common/certs.rs"]
mod certs;

const PROGRAM: &str = r#"use std.cli
use std.fs
use std.http
use std.net

/// Copies what comes on `from` to `to` until `from` ends.
fn relay(from: Connection, to: Connection) ! NetError uses Net {
    while true {
        const piece = (try from.read().timeout(60.seconds)) ?? break
        try to.write(piece)
    }
    to.close()
}

/// A proxy that opens each tunnel it is asked for, keeping the lines
/// it was sent first in `saw`.
fn tunnels(listener: Listener, saw: Shared<[String]>) ! NetError uses Net {
    while true {
        const conn = try listener.accept()
        const got = (try conn.read()) ?? continue
        const line = (got.text() ?? "").split(`\u{D}\n`)[0]
        const _s = saw.update(all => all + [line])
        const server = try net.connect(line.split(" ")[1])
        try conn.write(`HTTP/1.1 200 Connection established\u{D}\n\u{D}\n`.bytes())
        const _a = spawn relay(conn, server)
        const _b = spawn relay(server, conn)
    }
}

/// What a `GET url` through `via`, trusting `roots`, gave.
fn fetch(url: String, via: Proxy, roots: String) -> String uses Net {
    match http.request("GET", url, roots: roots, proxy: via) {
        ok(r) => `{r.status} {r.body.text() ?? "?"}`,
        err(e) => match e {
            HttpError.Network(_) => "Network",
            _ => `{e}`,
        },
    }
}

fn main() ! Error {
    const dir = cli.args()[0]
    const ca = try fs.read_text(`{dir}/ca.pem`)
    const cert = try fs.read_text(`{dir}/server.pem`)
    const key = try fs.read_text(`{dir}/server.key`)
    const h1 = try net.listen_tls("127.0.0.1:0", cert, key, protocols: ["http/1.1"])
    const _one = spawn http.serve(h1, r => http.text(200, `HTTP/1.1 {r.path}`))
    const h2 = try net.listen_tls("127.0.0.1:0", cert, key, protocols: ["h2", "http/1.1"])
    const _two = spawn http.serve(h2, r => http.text(200, `HTTP/2 {r.path}`))
    const none_yet: [String] = []
    const saw = Shared(none_yet)
    const proxy = try net.listen("127.0.0.1:0")
    const _p = spawn tunnels(proxy, saw)
    const via = Proxy(https: `http://{proxy.address()}`)
    print(fetch(`https://{h1.address()}/one`, via, ca))
    print(fetch(`https://{h2.address()}/two`, via, ca))
    print(fetch(`https://{h1.address()}/untrusted`, via, ""))
    const asked = saw.get().map(l => l.replace(h1.address(), "H1").replace(h2.address(), "H2"))
    print(asked.join(", "))
}
"#;

#[test]
fn https_goes_through_a_proxys_tunnel() {
    let expected = "200 HTTP/1.1 /one\n200 HTTP/2 /two\nNetwork\n\
        CONNECT H1 HTTP/1.1, CONNECT H2 HTTP/1.1, CONNECT H1 HTTP/1.1\n";
    certs::run_with_certificates("http-proxy", PROGRAM, expected);
}
