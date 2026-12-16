# 14.11.1 The client

Requests from a program: one at a time, in a session that keeps a connection open, stopped by cancelling, and through a `Client` that remembers where servers speak HTTP/3.

`http.get`, `http.post` and `http.request` give the server's response whatever its status: a 404 or a 500 is a `Response`, not an `HttpError`, so check `status`. They follow redirects, hold each request to its timeouts and decode a compressed body, as [14.11.11](11-around-a-request.md) says; `FetchLimits(max_redirects: 0)` gives a 301 or 302 back as it is, with its `location` header. Only the JSON calls, `get_json` and `post_json`, fail on a status:

```kavach
const r = try http.get("http://127.0.0.1:8080/missing")
if r.status == 404 {
    print("not there")
}
```

`post_json` sends its body with `content-type: application/json`, as `json_response` does. A status other than 2xx fails with `Status(code)`; a body that isn't the JSON of a `T` fails with `BadJson(error)`. With them, a service and its client share their types:

```kavach
use std.http
use std.json
use std.net

pub type Order {
    id: Int
    item: String
}

fn orders(r: Request) -> Response {
    const wanted = http.read_json<Order>(r) catch e => return http.text(400, "not an order")
    http.json_response(200, json.of(Order(id: wanted.id, item: `{wanted.item}, packed`)))
}

fn main() ! Error {
    const listener = try net.listen("127.0.0.1:8080")
    const server = spawn http.serve(listener, orders)
    const order = Order(id: 7, item: "pen")
    const packed = try http.post_json<Order>("http://127.0.0.1:8080/orders", json.of(order))
    print(packed.item)      // pen, packed
}
```

A client's HTTP/1.1 connection carries one request and its response (`connection: close`), but a `Client`'s, which it keeps for its next requests (14.11.11). `http.serve` keeps a connection open for more, as HTTP/1.1 does by default: it answers the requests in the order they come, and closes the connection when the client asks (`connection: close`, or HTTP/1.0 without `connection: keep-alive`), or when the client sends nothing for 5 seconds.

A session sends its requests one after another on its connection, each waiting for its response. A response that says no length runs until the server closes the connection (below), so the session's next request fails as one after any close does. When the server has closed the connection, the request fails with `Network(error: Failed(address: host, reason: "the server closed the connection"))`; open a new session to go on. A session is for one task at a time: two tasks sending on one session at once could each read the other's response. Give each task its own session.

```kavach
const api = try http.open("http://127.0.0.1:8080")
const user = try api.get("/users/1")
const made = try api.post("/users", body)
api.close()
```

A body's size comes from `content-length`, or the body comes in chunks (`transfer-encoding: chunked`, RFC 9112 7.1): requests and responses sent that way are read whole, chunk sizes and trailers left out. A response with neither runs until the server closes the connection, as HTTP/1.1 has it (RFC 9112 6.3); a request with neither has no body. An answer to `HEAD`, a `204` and a `304` have no body, whatever their headers say, and an interim answer (`103 Early Hints`) is skipped for the one after it. A chunked response cut off before its last chunk fails with `BadMessage`, and so does one cut off before its `content-length`. A response whose `content-length` isn't a number of bytes (digits only) fails with `BadMessage` too, its reason naming the header and the value: ``BadMessage(reason: "`content-length: abc` is not a length")``. It never counts as an empty body. `http.serve` answers such a request with 400. `https://` URLs go through `net.connect_tls`, offering `h2` and `http/1.1` (14.10): when the server chooses `h2`, the request goes over HTTP/2. Anything other than `http://` and `https://` gives `BadUrl`.

**Stopping a request.** A request stops when the task making it is cancelled (9.6), as the web's `AbortController` stops one: `task.cancel()`, or a time limit, `http.get(url).timeout(d)`. It stops at once, wherever it waits (connecting, sending its body or reading the answer); its connection is closed, so the server sees it end, and what it held is released.

```kavach
const fetching = spawn http.get("http://127.0.0.1:8080/slow")
fetching.cancel()                                          // the connection closes now
match http.get("http://127.0.0.1:8080/slow").timeout(2.seconds) {
    ok(r) => print(r.status),
    err(e) => print(e),                                    // timed out after 2000 ms
}
```

**A client that remembers.** `http.new_client(limits: FetchLimits = FetchLimits(), roots: String = "", proxy: Proxy? = none, jar: CookieJar? = none) -> Client` gives a client that keeps what servers tell it between requests. The program holds the `Client` value and passes it where requests are made; there is no hidden cache shared by the whole program, so a new client knows nothing, and a test starts from nothing. Copies of a client share what it learned, as copies of a `Shared` value do (6.2), so tasks can share one.

| Written | Gives |
|---|---|
| `http.new_client(limits:, roots:, proxy:, jar:) -> Client` | A client whose every response is held to `limits`, checking servers' certificates as `net.connect_tls` does with `roots` (a private authority's PEM certificates, or `"system"`, 14.10), over TCP and QUIC alike, and keeping cookies in `jar` ([14.11.12](12-kept-cookies.md)) when given one |
| `c.get(url)`, `c.post(url, body) -> Response ! HttpError` | `GET url`, or `POST url` with `body`, through `c` |
| `c.request(method, url, headers: [Header] = [], body: Bytes = Bytes([]), on_progress: fn(FetchProgress)? = none) -> Response ! HttpError` | Any method, as `http.request` sends it, through `c` |

What a client remembers is where an `https://` server says it also speaks HTTP/3: its `alt-svc` header (RFC 7838), such as the `alt-svc: h3=":8443"` that `http.serve` sends. The client's later requests to the same origin (scheme, host and port) go over HTTP/3, to that port on the same host, with any method, headers and body, each response held to the client's limits as `http.get3` holds one. The next `alt-svc` from that origin replaces what was remembered: `alt-svc: clear`, or one with no `h3` alternative on the same host, makes the client forget it. An alternative on another host (`h3="other.example.com:443"`) is not used yet, and neither are `ma` and `persist`: what is remembered stays until it is replaced or fails.

When connecting over QUIC fails (UDP blocked, nothing listening), the client forgets the alternative and sends the request over TCP, as RFC 7838 asks; nothing was sent yet, so nothing is sent twice. A request that fails after it was sent over HTTP/3 fails, as it may have reached the server, and the alternative is forgotten too, so the next request goes over TCP. An `http://` URL always goes over TCP. `http.get`, `http.request` and the other calls never move to HTTP/3: they keep nothing.

```kavach
const web = http.new_client()
const first = try web.get("https://example.com/")      // over TCP; it says `alt-svc: h3=":443"`
const second = try web.get("https://example.com/news") // over HTTP/3
```
