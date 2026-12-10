# 14.11.5 HTTP/3

HTTP/3 over QUIC: the client, `std.http.h3`, serving it, and mutual TLS.

HTTP/3 (RFC 9114) runs over QUIC (14.10). `http.get3(url)` sends `GET url` over HTTP/3 (`https://` only) and gives the same `Response` and `HttpError` as `http.get`. `http.get` itself stays on TCP and keeps nothing between requests; a `Client` chooses HTTP/3 on its own, once a server announces it (`alt-svc: h3=":443"`, *A client that remembers*, [14.11.1](01-client.md)). `http.serve` answers HTTP/3 too (below).

`std.http.h3` has the parts, for programs that speak HTTP/3 themselves. A message is `H3Message(headers: {String: String}, body: Bytes)`, with the pseudo-headers among its headers. Headers are compressed with QPACK (RFC 9204) using its static table and literals only: Kavach announces a dynamic table of size 0, so a server never refers to one.

| Function | Gives |
|---|---|
| `h3.request(conn, headers, body) -> H3Message ! H3Error` | Sends a request on `conn`, a connection from `net.connect_quic(address, ["h3"])` (`headers` start with `:method`, `:scheme`, `:authority`, `:path`), and reads the response, held to the default `FetchLimits` as `http.get3` holds one ([14.11.7](07-limits-and-safety.md)) |
| `h3.encode(headers) -> Bytes` | A QPACK header block of `Header(name:, value:)`s |
| `h3.decode(block) -> [Header] ! H3Error` | The headers of a QPACK block that uses no dynamic table |

`H3Error` is `Network(error: NetError) | Protocol(reason: String)`. A response past a limit fails with `Protocol`, its reason naming the field, as `TooLarge` names it: ``Protocol(reason: "the response is past max_body_bytes (10000000)")`` (for a maintainer's review).

One connection carries several requests, one after another or from several tasks at once, each on a stream of its own. The first request on a connection (stream 0) opens its control stream too, as RFC 9114 6.2.1 asks: one for each connection, however many requests it carries.

```kavach
const conn = try net.connect_quic("cloudflare-quic.com:443", ["h3"])
const reply = try h3.request(conn, [
    Header(name: ":method", value: "GET"),
    Header(name: ":scheme", value: "https"),
    Header(name: ":authority", value: "cloudflare-quic.com"),
    Header(name: ":path", value: "/"),
], Bytes([]))
print(reply.headers[":status"])       // 200
```

**Serving HTTP/3.** `http.serve(listener, handler, cert: cert, key: key, http3: true)` answers HTTP/3 as well, with the same handler: HTTP/1.1 and HTTP/2 on `listener` (TCP), and HTTP/3 over QUIC (`net.listen_quic`, 14.10) on UDP at the same address and port number, offering `h3`. The program sees the same `Request` and `Response` on all three ([decision 0022](../../../decisions/0022-http2-and-http3.md)). QUIC always runs over TLS 1.3, so `cert` and `key` (PEM text, as `net.listen_tls` takes them; `key` takes a secret) prove the server's identity; the TCP side is the program's listener, plain or TLS (`net.listen_tls` with the same certificate and `protocols: ["h2", "http/1.1"]`, since browsers move to HTTP/3 only from `https://`).

```kavach
use std.fs
use std.http
use std.net

fn hello(r: Request) -> Response {
    http.text(200, `hello from {r.path}`)
}

fn main() ! Error {
    const cert = try fs.read_text("server.pem")
    const key = try fs.read_text("server.key")
    const listener = try net.listen_tls("0.0.0.0:8443", cert, key, protocols: ["h2", "http/1.1"])
    try http.serve(listener, hello, cert: cert, key: key, http3: true)
}
```

Every answer sent over TCP then says where HTTP/3 is, with `alt-svc: h3=":8443"` (RFC 7838; the port is the listener's), so browsers and other clients move to HTTP/3 for the next requests. `http3: true` without `cert` and `key` fails at once, before anything is served: ``Failed(address:, reason: "HTTP/3 needs `cert:` and `key:`: QUIC always runs over TLS")``.

Over HTTP/3 each request stream's `handler` runs in a task of its own, as over HTTP/2; a client may have 100 streams open at once on a connection, the limit QUIC tells it. The same `ServeLimits` hold, counted together with the TCP side's connections and requests in flight. A request's frames are counted as `http.get3` counts a response's, each by the length it declares: its headers past `max_header_bytes` get 431, its body past `max_body_bytes` 413. All of it must come within `header_timeout`, plus the time `min_body_rate` gives its body, or it gets 408; broken frames get 400. Past `max_connections` a new connection is closed, and past `max_in_flight` a request gets 503 with `retry-after`. A connection with no request open for `idle_timeout` is closed. A handler that panics gets 500; a `HEAD` answer is its headers alone; a streamed response is sent as it is read. `r.peer` is the client's address, and `r.client_cert` the names on its certificate with mutual TLS (below), `none` otherwise.

A request's body is read as over HTTP/1.1 (*Large bodies*, [14.11.2](02-server.md)): up to `buffered_body` whole into `r.body`, and a larger one, by its `content-length`, left for the handler to read with `r.read_body()`, the bytes of its DATA frames as they come, other frames left out. A `content-length` past `max_body_bytes` gets 413 before the body is read; a body without one is read whole. A read fails when the client ends its stream before the length it gave, or sends more than that. A body the handler doesn't read to its end is read and dropped after the answer, so the connection's other requests go on (for a maintainer's review).

When the client closes its connection, or the connection is lost, the handlers of its requests still being answered are cancelled (9.6), as over HTTP/1.1 (*A client that leaves*, [14.11.2](02-server.md)), and no answer is sent. A handler reading its body is watched too, as the watch reads no stream (for a maintainer's review). A client that resets one request's stream alone is not watched yet.

On a stop signal, new HTTP/3 connections are closed at once. Each open one is told with `GOAWAY` on its control stream (RFC 9114 5.2), naming the first request stream it won't answer, so the client sends its later requests on a new connection; the requests under way finish, then the connection closes, within the same `drain_timeout`.

**Mutual TLS over HTTP/3.** With `clients` (PEM certificates), every HTTP/3 client must present a certificate signed by one of them, as `net.listen_quic` asks it (14.10); a client without one fails its handshake and never reaches the handler. `clients` is for the QUIC side only: the TCP side asks for certificates when its listener does, so give `net.listen_tls` the same `clients`. A client proves who it is with `cert` and `key` on `net.connect_quic`.

```kavach
const ca = try fs.read_text("clients-ca.pem")
const listener = try net.listen_tls("0.0.0.0:8443", cert, key, protocols: ["h2", "http/1.1"], clients: ca)
try http.serve(listener, hello, cert: cert, key: key, http3: true, clients: ca)
```
