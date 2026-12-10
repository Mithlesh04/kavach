# 14.11 std.http

HTTP/1.1, HTTP/2 and HTTP/3 clients and servers, written in Kavach on top of `std.net` (`stdlib/http/`), behind `Net` ([decision 0022](../../decisions/0022-http2-and-http3.md)).

```kavach
pub type Request { method: String, path: String, query: String = "", headers: [Header], body: Bytes, stream: BodyStream? = none, peer: String = "", client_cert: ClientCert? = none }
pub type Response { status: Int, headers: [Header], body: Bytes, stream: Stream<Bytes>? = none, file: String? = none, take_over: TakeOver? = none }
pub type HttpError = Network(error: NetError) | BadUrl(url: String) | BadMessage(reason: String) |
    Status(code: Int) | BadJson(error: JsonError) | TooLarge(field: String, limit: Int)
```

A served request's `path` is the path alone, without the `?query`: `GET /search?q=tea` reaches the handler with `r.path == "/search"`. Its `query` is the text after `?`, as sent, and `""` when there is none: here `r.query == "q=tea"`. `http.parse_query(r.query)` splits it into its names and values, decoded (*URLs in parts*, below).

A served request's `peer` is the address of whoever opened the connection (`conn.peer()`, 14.10), for limits per client; behind a proxy it is the proxy's, so trust a forwarded address only from a proxy you list. A request made by hand has `""`. With mutual TLS, `r.client_cert` holds the names on the client's certificate (`conn.client_cert()`, 14.10), for allowing callers by name; `none` otherwise.

The server sets the other fields; a program rarely writes them itself. A request's `stream` holds a body too large to read whole, which `r.read_body()` reads (*Large bodies*, below). A response's `stream` is sent after `body` (*Large bodies*), `file` is the file `http.file` sends, and `take_over` is what runs on the connection after the head, set by `http.websocket` and `http.events`.

Headers are a list of `Header(name:, value:)` in the order they are sent, names in lower case, and a name may come more than once: two `set-cookie` lines stay two headers, never one value. `r.header(name)` gives the first value of a name (`String?`, the name in any case), and `r.headers_named(name)` all of them, in order ([decision 0087](../../decisions/0087-http-headers-and-server-limits.md)).

```kavach
fn login(r: Request) -> Response {
    const client = r.header("User-Agent") ?? "unknown"
    Response(status: 200, headers: [
        Header(name: "set-cookie", value: "session=abc; HttpOnly"),
        Header(name: "set-cookie", value: "theme=dark"),
    ], body: `hello, {client}`.bytes())
}
```

| Function | Gives |
|---|---|
| `http.get(url) -> Response ! HttpError` | `GET url` |
| `http.post(url, body) -> Response ! HttpError` | `POST url` with `body` (`Bytes`) |
| `http.request(method, url, headers: [Header] = [], body: Bytes = Bytes([]), limits: FetchLimits = FetchLimits(), roots: String = "") -> Response ! HttpError` | Any method, with the headers given and a body: a form post with basic auth, a bearer token, `PUT`, `PATCH`, `DELETE`, `if-none-match`. HTTP/2 when the server offers it with TLS, else HTTP/1.1; `host`, `content-length` and `connection` are the client's own, so ones given are left out. The response is held to `limits` (below). An `https://` server's certificate is checked as `net.connect_tls` checks it with `roots` (a private authority's PEM certificates, or `"system"`, 14.10) |
| `http.get3(url, roots: String = "") -> Response ! HttpError` | `GET url` over HTTP/3, the server's certificate checked as `net.connect_quic` checks it with `roots` |
| `http.open(url, limits: FetchLimits = FetchLimits(), roots: String = "") -> Session ! HttpError` | A session: one HTTP/1.1 connection to the server of `url` (`http://` or `https://`; the path is not used), kept open for several requests, each response held to `limits`, an `https://` server's certificate checked with `roots` as `http.request` checks it |
| `s.get(path)`, `s.post(path, body) -> Response ! HttpError` | A request on session `s`'s connection, waiting for its response |
| `s.request(method, path, headers: [Header] = [], body: Bytes = Bytes([])) -> Response ! HttpError` | The same as `http.request`, on session `s`'s connection |
| `s.close()` | Closes the session's connection |
| `http.serve(listener, handler, limits: ServeLimits(), cert: String = "", key: String = "", http3: Bool = false, clients: String = "") ! NetError` | Serves HTTP on `listener`: each connection in a task of its own, on any core (`spawn cores`, 9.8), its requests answered by `handler: fn(Request) -> Response`, each client held to `limits` (below). With `http3: true`, HTTP/3 too, on the same port number (below). It runs until the function that called it returns, which cancels it (9.2) |
| `http.text(status, body) -> Response` | A response with text |
| `http.get_json<T>(url) -> T ! HttpError` | `GET url`, the response's JSON body decoded into a `T` (`json.decode<T>`, 2.12) |
| `http.post_json<T>(url, body) -> T ! HttpError` | `POST url` with the `Json` value `body`, the response's JSON decoded into a `T` |
| `http.json_response(status, value) -> Response` | A response with the `Json` value `value` (write `json.of(order)` for a typed value) |
| `http.read_json<T>(request) -> T ! JsonError` | A request's JSON body decoded into a `T` |
| `http.percent_encode(text) -> String` | `text` ready for a URL's path segment or query value: each UTF-8 byte but RFC 3986's unreserved characters (ASCII letters, digits, `-`, `.`, `_`, `~`) written `%XX`, in capitals (below) |
| `http.percent_decode(text) -> String ! HttpError` | `text` with each `%XX` turned back into its byte; `BadUrl(url: text)` for a `%` without two hexadecimal digits after it, or bytes that aren't UTF-8 (below) |

```kavach
use std.http
use std.net

fn hello(r: Request) -> Response {
    http.text(200, `hello from {r.path}`)
}

fn main() ! Error {
    const listener = try net.listen("127.0.0.1:8080")
    const server = spawn http.serve(listener, hello)
    const page = try http.get("http://127.0.0.1:8080/home")
    print(page.body.text() ?? "")      // hello from /home
}
```

`http.get`, `http.post` and `http.request` give the server's response whatever its status: a 404 or a 500 is a `Response`, not an `HttpError`, so check `status`. They don't follow redirects: a 301 or 302 comes back as it is, with its `location` header. Only the JSON calls, `get_json` and `post_json`, fail on a status:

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

A client's HTTP/1.1 connection carries one request and its response (`connection: close`). `http.serve` keeps a connection open for more, as HTTP/1.1 does by default: it answers the requests in the order they come, and closes the connection when the client asks (`connection: close`, or HTTP/1.0 without `connection: keep-alive`), or when the client sends nothing for 5 seconds.

`http.serve` spreads its connections over every core of the machine: each connection's task is spawned with `spawn cores` (9.8), so in native code (`run --native` and `kavach build`) handlers run at once on all cores, and the interpreter answers them on one core, in turn, with the same responses. A handler is a function value, so it shares nothing with the others but what it reaches through a `Shared` value (6.2) or a channel. What handlers print keeps the order `spawn cores` tasks keep ([decision 0049](../../decisions/0049-tasks-on-all-cores-keep-the-programs-order.md)): each handler's own lines in the order it prints them, whole. One task accepts the connections and hands each to a core; measured on Windows (24 cores, 32 clients making 200 requests each on kept-open connections), a handler that computes answered in 2.5–3.0 s instead of 18–20 s on one core, and one that does nearly nothing in 131–221 ms instead of 461–633 ms.

**Limits.** A server faces clients that are slow, large or hostile, so `http.serve` holds each one to `ServeLimits`, whose every field has a safe default: `http.serve(listener, handler)` is already protected. A program changes the ones it needs.

```kavach
pub type ServeLimits {
    pub max_header_bytes: Int = 16_384        // 431 past it
    pub max_body_bytes: Int = 10_000_000      // 413 past it, refused by `content-length` before the body is read
    pub buffered_body: Int = 1_000_000        // larger bodies are read by the handler, `r.read_body()`
    pub header_timeout: Duration = 10.seconds // 408 when a request's line and headers take longer
    pub min_body_rate: Int = 1_000            // bytes a second, after a second's grace: 408 when slower
    pub idle_timeout: Duration = 5.seconds    // a kept-open connection waiting for its next request
    pub max_connections: Int = 10_000         // 503 past it
    pub max_in_flight: Int = 1_000            // requests being answered at once: 503 past it
    pub retry_after: Int = 1                  // what `retry-after` says on a 503, in seconds
    pub drain_timeout: Duration = 10.seconds  // on a stop signal, how long to finish the requests under way
    pub follow_trace: Bool = true             // continue a request's `traceparent`; `false`: a trace of its own
}

const server = spawn http.serve(listener, upload, limits: ServeLimits(max_body_bytes: 100_000_000))
```

A request that breaks a limit is answered with its status and the connection closed; the handler never sees it. A client sending its headers a byte at a time (slowloris) holds a task for at most `header_timeout`, and one sending a body too slowly for at most a second past what `min_body_rate` allows. A request with `expect: 100-continue` gets `100 Continue` once its `content-length` is known to fit, before it sends the body. A 503 says `retry-after`, so well-behaved clients wait before trying again. The counts of connections and requests are kept across every core.

**A client that leaves.** While a request is answered, `http.serve` keeps reading its connection, as Go's server does. When the client closes it, the handler's task is cancelled (9.6), so a request nobody waits for stops using the server; no answer is sent. A handler that panics gets 500, and the server goes on. Anything the client sends meanwhile (the next request, sent ahead) is kept for after the answer.

**Large bodies.** A request's body up to `buffered_body` (a `ServeLimits` field, 1 MB) is read whole into `r.body`. A larger one, up to `max_body_bytes`, is left for the handler to read as it comes, a piece at a time, with `r.read_body() -> Bytes? ! NetError` (`none` once it has all come): an upload of any size then needs no more memory than a piece ([decision 0089](../../decisions/0089-streamed-http-bodies.md)). Such a request's `r.body` is empty. It isn't watched for the client leaving, as its handler reads the connection itself; a read fails when the client goes. A body the handler doesn't read to its end closes the connection after the answer. `r.body_chunks() -> Stream<Bytes> ! NetError` gives the pieces not read yet as a stream (2.22), each as `r.read_body()` gives it, and a body read whole as one piece (none for an empty body).

A response can be sent as it is read: `Response(status:, headers:, body:, stream:)` takes a `Stream<Bytes>` (2.22) as `stream`, such as `fs.chunks` gives (14.3), and `body` is then sent before it. The response says its length when its headers give `content-length`, and comes in chunks otherwise. `http.file(path) -> Response ! FsError` answers with a file that way, its `content-type` from the file's extension and its `content-length` from its size, so a file of any size is sent without being held in memory. On a plain connection (not TLS, not HTTP/2) on Linux, the system sends it straight from the file to the socket (`sendfile`), with no copy through the program; elsewhere it is read and sent piece by piece. Its `Response` says which file in its `file` field.

```kavach
fn upload(r: Request) -> Response uses Net {
    let total = 0
    while true {
        const piece = r.read_body() catch e => return http.text(400, "upload cut off")
        total += (piece ?? break).len()
    }
    http.text(200, `got {total} bytes`)
}

fn download(r: Request) -> Response uses Fs.read {
    http.file("./files/report.pdf") catch e => http.text(404, "no such file")
}
```

**`HEAD` and the length.** Every answer carries one `content-length` at most. A plain body's is its length; a streamed one's is the handler's `content-length` header, or it comes in chunks without one. `http.serve` answers a `HEAD` request itself: it runs the handler as for `GET` and sends the status and headers alone, never the body, the stream or the file. The length is the handler's `content-length` when it gives one, else the body's when there is no stream, else none; a `HEAD` answer is never chunked. Over HTTP/2 the headers end the stream. So one handler serves both:

```kavach
fn page(r: Request) -> Response uses Fs.read {
    // `HEAD /report.pdf` gets the file's `content-type` and
    // `content-length`, and no bytes of the file.
    http.file("./files/report.pdf") catch e => http.text(404, "no such file")
}
```

A session (`http.open`) reads a `HEAD` answer's head alone, whatever length it names.

**Forms with files.** A `multipart/form-data` body (an HTML form with files) is read a part at a time, each part's data as it comes, so a large upload is never all in memory ([decision 0090](../../decisions/0090-forms-read-part-by-part.md)). `http.form(r) -> Form ! HttpError` opens it, from `r.body` or from `r.read_body()` alike.

| Written | Gives |
|---|---|
| `form.next() -> FormPart? ! HttpError` | The next part, or `none` after the last; data of the part before not read yet is skipped |
| `part.name`, `part.filename`, `part.content_type` | The field's name, the file's name (`String?`, `none` for a plain field) and its `content-type` (`text/plain` when not given) |
| `part.read() -> Bytes? ! HttpError` | The part's next piece of data, or `none` at its end |
| `part.text() -> String ! HttpError` | The rest of the part as text: for small fields |

A form that isn't `multipart/form-data`, has no boundary, or is cut off fails with `BadMessage`.

```kavach
fn upload(r: Request) -> Response ! HttpError uses Net, Console {
    const form = try http.form(r)
    let received = 0
    while true {
        const part = (try form.next()) ?? break
        if part.filename == none {
            print(`{part.name} = {try part.text()}`)
            continue
        }
        while true {
            received += ((try part.read()) ?? break).len()
        }
    }
    http.text(200, `received {received} bytes`)
}
```

**Sending forms.** `http.post_form(url, fields: [Param]) -> Response ! HttpError` posts a plain form: `content-type: application/x-www-form-urlencoded`, its body `http.query_text(fields)`. `http.post_multipart(url, fields: [FormField]) -> Response ! HttpError` posts a `multipart/form-data` form, as the web's `FormData` does. A `FormField(name: String, value: Bytes = Bytes([]), filename: String? = none, content_type: String = "", stream: Stream<Bytes>? = none)` is a plain field, or a file when it has a `filename`; its data is `value`, then each piece of `stream`, so a file given as `fs.chunks(path, 65_536)` (14.3) is read from disk as it is sent, never whole in memory. A file's `content_type` is `application/octet-stream` when not given. The form goes over HTTP/1.1, in chunks, between boundaries made of random bytes; a `"`, CR or LF in a name or a file's name is sent as `%22`, `%0D` or `%0A`, as browsers send them. Both hold the response to the default `FetchLimits`.

```kavach
const photo = FormField(name: "photo", filename: "cat.jpg", content_type: "image/jpeg", stream: try fs.chunks("cat.jpg", 65_536))
const r = try http.post_multipart("https://shop.example/upload", [FormField(name: "title", value: "Cat".bytes()), photo])
```

`http.form_fields(r) -> [Param] ! HttpError` reads a plain form a server was sent: an `application/x-www-form-urlencoded` body, from `r.body` or `r.read_body()` alike, split by `http.parse_query`. A body of another type, one that isn't UTF-8, or a `%` without two hexadecimal digits fails with `BadMessage`.

**WebSockets and events.** A handler can answer with a response that takes over the connection ([decision 0092](../../decisions/0092-websockets-and-server-sent-events.md)): the server sends its head, then gives the connection to a function, on the connection's own task, until that function returns.

| Written | Gives |
|---|---|
| `http.websocket(r, session: fn(WebSocket) ! NetError) -> Response` | Accepts a WebSocket (RFC 6455): `101 Switching Protocols`, then `session`; 400 for a request that isn't one |
| `http.events(r, feed: fn(EventStream) ! NetError) -> Response` | Server-sent events: `200` with `text/event-stream`, then `feed` |
| `http.websocket_connect(url, roots: String = "") -> WebSocket ! HttpError` | A client's WebSocket to `ws://` or `wss://` `url`, a `wss://` server's certificate checked with `roots` as `http.request` checks it |
| `ws.receive() -> WsMessage? ! NetError` | The next message, `WsMessage.Text(text)` or `WsMessage.Binary(data)`, or `none` once the other end closed |
| `ws.send_text(text)`, `ws.send_bytes(data)` | Sends one message |
| `ws.close()` | Says goodbye and closes the connection |
| `out.send(data, event: "", id: "")` | Sends one event; each line of `data` is a `data:` line |

Pings are answered without the program seeing them. A message larger than `max_body_bytes` closes the socket with status 1009. One task may `receive` while other tasks send on the same WebSocket (copies of it share the connection, as a `Connection`'s do): sends take turns, in the order they asked, and each writes its whole message, so two messages never mix on the wire. Receiving is for one task at a time. A WebSocket or an event stream counts as a connection, not as a request in flight. Over HTTP/2 and HTTP/3 neither is offered yet: such a request gets 501.

```kavach
fn chat(r: Request) -> Response {
    if r.path == "/news" {
        return http.events(r, out => {
            try out.send("hello", event: "greeting")
        })
    }
    http.websocket(r, ws => {
        while true {
            const message = (try ws.receive()) ?? break
            match message {
                WsMessage.Text(text) => try ws.send_text(`you said {text}`),
                WsMessage.Binary(data) => try ws.send_bytes(data),
            }
        }
    })
}
```

**Traces.** `http.serve` runs each handler in a span named by the request's method (`GET`; a router names it with its route, `log.name_span("GET /orders/{id}")`, never the raw path), continuing the trace of the request's W3C `traceparent` header when it has one; `http.request` and the other calls send the current span's `traceparent` (14.12, [decision 0107](../../decisions/0107-traces-and-metrics.md)). A server the internet reaches directly sets `follow_trace: false` in its `ServeLimits`: each request then starts a trace of its own, so a client can't choose trace ids or join its requests to someone else's trace, as OpenTelemetry advises at a trust boundary.

**Stopping.** `http.serve` holds the program's stop (`cli.on_stop`, 5.8) for `drain_timeout`. On Ctrl+C or `SIGTERM` (how Docker and Kubernetes stop a container), it answers new connections with 503, closes those waiting for their next request, finishes the requests under way, and then lets go, so the program ends without cutting a response off. A second signal ends it at once.

A session sends its requests one after another on its connection, each waiting for its response. A response that says no length runs until the server closes the connection (below), so the session's next request fails as one after any close does. When the server has closed the connection, the request fails with `Network(error: Failed(address: host, reason: "the server closed the connection"))`; open a new session to go on. A session is for one task at a time: two tasks sending on one session at once could each read the other's response. Give each task its own session.

```kavach
const api = try http.open("http://127.0.0.1:8080")
const user = try api.get("/users/1")
const made = try api.post("/users", body)
api.close()
```

A body's size comes from `content-length`, or the body comes in chunks (`transfer-encoding: chunked`, RFC 9112 7.1): requests and responses sent that way are read whole, chunk sizes and trailers left out. A response with neither runs until the server closes the connection, as HTTP/1.1 has it (RFC 9112 6.3); a request with neither has no body. An answer to `HEAD`, a `204` and a `304` have no body, whatever their headers say, and an interim answer (`103 Early Hints`) is skipped for the one after it. A chunked response cut off before its last chunk fails with `BadMessage`, and so does one cut off before its `content-length`. A response whose `content-length` isn't a number of bytes (digits only) fails with `BadMessage` too, its reason naming the header and the value: ``BadMessage(reason: "`content-length: abc` is not a length")``. It never counts as an empty body. `http.serve` answers such a request with 400. `https://` URLs go through `net.connect_tls`, offering `h2` and `http/1.1` (14.10): when the server chooses `h2`, the request goes over HTTP/2. Anything other than `http://` and `https://` gives `BadUrl`.

**What a URL may hold.** A URL can come from outside, so the client takes only a plain one, and a URL can never add a line or a header to a request. After `http://` or `https://` comes the host: a name of ASCII letters, digits, `-`, `.` and `_`, at most 253 characters (a name past ASCII is written in its `xn--` form), or an IPv6 address in brackets, `http://[::1]:8080/`. Then an optional port, 1 to 65535 (80 or 443 when left out), then the path. Anything else gives `BadUrl` before anything is sent: a user and password before the host (`http://user:pw@host/`; send them in an `authorization` header), an empty or unreadable port, and a control character (a CR, LF, tab or NUL) anywhere in the URL. It is an error value, not a contract, so a bad URL written in the code compiles and fails when the call runs. The path and its `?query` are sent as written, `..` included; a space and characters past ASCII are sent percent-encoded (`/a b` is sent as `/a%20b`), and the `#fragment` is not sent. `http.websocket_connect` takes `ws://` and `wss://` URLs by the same rules, and a session's `s.get(path)` and the other session calls take their `path` by the rules of a path.

```kavach
match http.get("http://user:pw@example.com/") {
    ok(r) => print(r.status),
    err(e) => print(e),        // BadUrl(url: "http://user:pw@example.com/")
}
```

**Encoding a URL's parts.** The client sends a path as written, so text put into a URL (a search word, a name with a `/` or a `&`) is encoded first with `http.percent_encode(text)`: every byte of its UTF-8 but RFC 3986's unreserved characters (ASCII letters, digits, `-`, `.`, `_`, `~`) becomes `%XX`, in capitals, so `&`, `=`, `/`, `?`, `+`, `%` and a space can't change what the URL means. `http.percent_decode(text)` turns each `%XX` back into its byte, in capitals or not; a `+` stays a `+` (a form's `+` for a space is the form's own rule). A `%` without two hexadecimal digits after it, or bytes that aren't UTF-8, fail with `BadUrl(url: text)`.

```kavach
const q = http.percent_encode("tea & café")
print(q)                                   // tea%20%26%20caf%C3%A9
print(try http.percent_decode(q))          // tea & café
match http.percent_decode("100%") {
    ok(t) => print(t),
    err(e) => print(e),                    // BadUrl(url: "100%")
}
```

**URLs in parts.** `http.parse_url(text) -> Url ! HttpError` splits a URL as the web's `URL` does, and `url.text()` puts one together again. It takes `http://`, `https://`, `ws://` and `wss://` URLs by the rules above, and fails with `BadUrl` as a request would. `Url(scheme: String, host: String, port: Int, path: String = "/", query: [Param] = [], fragment: String = "")` holds the scheme without `://`, the host as written (an IPv6 address in its brackets), the port (the scheme's own when left out: 80, or 443 for `https` and `wss`), the path and the fragment percent-encoded, as sent (`http.percent_decode` decodes them), and the query as a list of `Param(name: String, value: String)`, decoded. `url.text()` writes the port only when it isn't the scheme's own, and the query with `http.query_text`.

| Function | Gives |
|---|---|
| `http.parse_query(text) -> [Param] ! HttpError` | The names and values in a query or a form's text, in order, a name given twice kept twice: split at each `&` (empty pieces left out), then at the first `=` (none: the value is `""`), each `+` read as a space and each part percent-decoded; fails as `http.percent_decode` does |
| `http.query_text(params) -> String` | `params` as a query: `name=value` joined with `&`, each name and value percent-encoded with `http.percent_encode` |

```kavach
const url = try http.parse_url("https://shop.example/search?q=green+tea&page=2#top")
print(url.port)                                           // 443
print(url.query.find(p => p.name == "q")?.value)          // green tea
const next = Url(scheme: url.scheme, host: url.host, port: url.port, path: url.path,
    query: [Param(name: "q", value: "green tea"), Param(name: "page", value: "3")])
print(next.text())                     // https://shop.example/search?q=green%20tea&page=3
```

**What a request may hold.** A request's method and headers often come from outside too, so they can't add a line either. A method must be an HTTP token (RFC 9110 5.6.2): one or more ASCII letters, digits and ``!#$%&'*+-.^_`|~``. So must a header's name. A header's value must not hold a CR, LF or NUL; a tab and characters past ASCII are fine. Anything else fails with `BadMessage` before anything is sent: in `http.request` and a session's `s.request`, over HTTP/1.1 and HTTP/2 alike (HTTP/2 sends header names in lower case). The other calls choose their method and headers themselves.

```kavach
const id = `7\u{D}\nx-admin: yes`
match http.request("GET", "http://127.0.0.1:8080/", headers: [Header(name: "x-id", value: id)]) {
    ok(r) => print(r.status),
    err(e) => print(e),        // BadMessage(reason: "the value of header x-id holds a CR, LF or NUL")
}
```

**What a response may hold.** `http.serve` holds a handler's response to the same rule, so text a handler copies into a header (a name from the request, a redirect's `location`) can't add a line to its answer (response splitting). A response with a header whose name isn't a token, or whose value holds a CR, LF or NUL, is not sent: the client gets 500 in its place, over HTTP/1.1 and HTTP/2 alike, as for a handler that panics. The server logs why at `error` (14.12), as `BadResponse(reason: "the value of header location holds a CR, LF or NUL")`.

The server sends a response's header names in lower case, whatever case the handler wrote them in. So a `Content-Length` from a handler is its `content-length`, and the answer still carries one length at most (*`HEAD` and the length*, above).

**What a request to a server may hold.** Over HTTP/2 and HTTP/3, a request with a header whose name isn't an HTTP token in lower case (a pseudo-header's, such as `:path`, after its `:`), or whose value holds a CR, LF or NUL, is malformed (RFC 9113 8.2.1, RFC 9114 4.2). `http.serve` answers it with 400 and never runs the handler.

```kavach
const reply = try h2.request(conn, [
    Header(name: ":method", value: "GET"), Header(name: ":scheme", value: "http"),
    Header(name: ":authority", value: "localhost"), Header(name: ":path", value: "/"),
    Header(name: "x-id", value: `7\u{D}\nx-admin: yes`),
], Bytes([]))
print(reply.headers.get(":status") ?? "?")    // 400
```

Over HTTP/1.1 a CR and LF together end a header line. A header line with whitespace before its colon or at its start, or with a lone CR or LF or a NUL in its value, is malformed too (RFC 9112 5.1, 5.5). `http.serve` answers that with 400, and the handler never runs. It does the same for a request it can't read at all.

```kavach
conn.write(`GET / HTTP/1.1\r\nhost: x\r\nx-id : 7\r\n\r\n`.bytes())   // HTTP/1.1 400 Bad Request
```

**Stopping a request.** A request stops when the task making it is cancelled (9.6), as the web's `AbortController` stops one: `task.cancel()`, or a time limit, `http.get(url).timeout(d)`. It stops at once, wherever it waits (connecting, sending its body or reading the answer); its connection is closed, so the server sees it end, and what it held is released.

```kavach
const fetching = spawn http.get("http://127.0.0.1:8080/slow")
fetching.cancel()                                          // the connection closes now
match http.get("http://127.0.0.1:8080/slow").timeout(2.seconds) {
    ok(r) => print(r.status),
    err(e) => print(e),                                    // timed out after 2000 ms
}
```

**A client's limits.** A server can be broken or hostile too: one that sends headers or a body without end would make a client read until its memory runs out. So every response a client reads is held to `FetchLimits`, whose fields have safe defaults, as a server is held to `ServeLimits`: `http.get(url)` is already protected. `http.request` and `http.open` take `limits:` for the calls that need more; `http.get`, `http.post` and the JSON calls use the defaults. A maintainer kept these defaults (2026-11-29).

```kavach
pub type FetchLimits {
    pub max_header_bytes: Int = 65_536     // a response's status line and headers
    pub max_body_bytes: Int = 10_000_000   // a response's body; refused by `content-length` before it is read
}

const dump = try http.request("GET", "https://example.com/dump.tar", limits: FetchLimits(max_body_bytes: 500_000_000))
```

A response past a limit fails with `TooLarge(field:, limit:)`, naming the `FetchLimits` field to raise and its value, as soon as it is known: a `content-length` larger than `max_body_bytes` before the body is read, a body without one once more than that has come. A chunked body counts as it comes on the wire, chunk sizes included, until its last chunk, as `http.serve` counts one. The connection is closed; a session's next request then fails. An HTTP/2 answer is held to both: its body to `max_body_bytes`, and its headers to `max_header_bytes`, each header block counted as it comes, HEADERS and CONTINUATION frames by their lengths, and the headers in it as HTTP/1.1 writes them (`name: value` and a line end), so a short block that names one long entry of the HPACK table many times is refused too. An HTTP/3 answer (`http.get3`) is held to both, each frame counted by the length it declares as soon as that has come: DATA frames, their type and length included, toward `max_body_bytes`, and every other frame toward `max_header_bytes`. `http.websocket_connect` holds the server's answer to the default `max_header_bytes`, and each message it receives to the default `max_body_bytes`, as a server holds a WebSocket's messages to its `max_body_bytes`.

A client reads a response's body, and a WebSocket's messages, in time in proportion to their size, however many pieces or frames they come in: what has come is never copied again for each new piece.

So does a reader of HTTP/2 bodies on a connection that carries several streams at once: `http.serve` reading a request's body, `h2.next` a request's, and an `H2Client` (below) each answer, the bytes of each stream kept apart as they come and joined in order once its message is whole.

`http.serve` answers HTTP/2 too, from a client that starts with the HTTP/2 preface without TLS ("prior knowledge", as services calling each other do). It answers that connection's requests at once, as they arrive: each stream's `handler` runs in a task of its own, so one slow handler holds up no other, and each response is sent when it is ready. At most 100 streams are answered at once on a connection, which the server tells the client (`SETTINGS_MAX_CONCURRENT_STREAMS`); a client with more streams open than that is cut off, its connection closed. A handler that panics gets 500. The program sees the same `Request` and `Response` either way.

The same `ServeLimits` hold over HTTP/2, counted together with HTTP/1.1's connections and requests in flight. A request's headers are counted as a client counts an answer's (HEADERS and CONTINUATION frames by their lengths, and the headers in them as HTTP/1.1 writes them): past `max_header_bytes` they get 431. A body larger than `max_body_bytes`, by its `content-length` or as it comes, gets 413. A request must come whole within `header_timeout` from its first frame, plus the time `min_body_rate` gives its body, or it gets 408. Each of these is answered on its stream without running the handler, and the connection is then closed, as an HTTP/1.1 one is. Past `max_in_flight` a request gets 503 with `retry-after`, and a connection with no request coming or being answered for `idle_timeout` is closed.

```kavach
const limits = ServeLimits(max_header_bytes: 200, max_body_bytes: 10)
const server = spawn http.serve(listener, handler, limits: limits)
// An HTTP/2 POST with a body of 50 bytes: `:status` 413, and the connection closed
```

`std.http.h2` has the parts, for programs that speak HTTP/2 themselves (gRPC, for one). A message is `H2Message(stream: Int, headers: {String: String}, body: Bytes)`, with the pseudo-headers (`:method`, `:path`, `:status`, …) among its headers. Flow control is handled: a large body waits for the other side's window. Server push is never used, and stream priorities are ignored.

| Function | Gives |
|---|---|
| `h2.request(conn, headers, body) -> H2Message ! H2Error` | Sends one request on a new connection (`headers` start with `:method`, `:scheme`, `:authority`, `:path`) and reads the response |
| `h2.connect(conn) -> H2Client ! H2Error` | Starts a connection that takes many requests, so a service connects once instead of once per call |
| `c.request(headers, body) -> H2Message ! H2Error` | Sends one request on `c`, on a stream of its own, and reads its response. Requests from several tasks are open at once: their sends take turns, in the order they asked, and each answer goes to the task that asked, in whatever order the server sends them. A stream the server resets fails only its own request |
| `c.going_away() -> Bool` | Whether the server said it is going away (GOAWAY) or the connection broke: a pool replaces such a client with a new one |
| `c.close()` | Closes the connection once the request being answered is done; a request after it fails with `Protocol`. A client is also closed when its last holder lets it go, as its connection is (14.10) |
| `h2.accept(conn, data) -> Link ! H2Error` | The server side of a connection that began with `data` |
| `h2.next(link) -> Next ! H2Error` | `Next(link:, message:)`: the next whole request, or `none` once the client is done |
| `h2.respond(link, stream, headers, body) -> Link ! H2Error` | Sends the response on `stream`; `headers` start with `:status` |
| `h2.begin(conn, headers) -> Link ! H2Error` | Opens a request on a new connection and leaves its stream open: `send_data` sends the body piece by piece while `pull` reads the answer as it arrives |
| `h2.send_data(link, stream, data, end) -> Link ! H2Error` | Sends `data` on `stream`; `end: Bool` ends this side of the stream |
| `h2.send_headers(link, stream, headers) -> Link ! H2Error` | Sends a response's headers and leaves the stream open |
| `h2.send_trailers(link, stream, trailers) -> Link ! H2Error` | Sends header fields after the body, ending the stream |
| `h2.watch(link) -> H2Watched ! H2Error` | The server side piece by piece: `H2Watched(link:, event:)`, where the event is `StreamOpened(stream, headers)` as soon as a request's headers arrive, `StreamData(stream, data)` as its body arrives, `StreamEnded(stream)`, or `ClientDone`. A server uses `watch` or `next`, not both |

`H2Error` is `Network(error: NetError) | Protocol(reason: String) | Reset(stream: Int, code: Int)`.

```kavach
const conn = try net.connect("127.0.0.1:8080")
const reply = try h2.request(conn, [
    Header(name: ":method", value: "GET"),
    Header(name: ":scheme", value: "http"),
    Header(name: ":authority", value: "localhost"),
    Header(name: ":path", value: "/"),
], Bytes([]))
print(reply.headers[":status"])       // 200
```

HTTP/3 (RFC 9114) runs over QUIC (14.10). `http.get3(url)` sends `GET url` over HTTP/3 (`https://` only) and gives the same `Response` and `HttpError` as `http.get`. `http.get` itself stays on TCP and keeps nothing between requests; a `Client` chooses HTTP/3 on its own, once a server announces it (`alt-svc: h3=":443"`, *A client that remembers*, below). `http.serve` answers HTTP/3 too (below).

`std.http.h3` has the parts, for programs that speak HTTP/3 themselves. A message is `H3Message(headers: {String: String}, body: Bytes)`, with the pseudo-headers among its headers. Headers are compressed with QPACK (RFC 9204) using its static table and literals only: Kavach announces a dynamic table of size 0, so a server never refers to one.

| Function | Gives |
|---|---|
| `h3.request(conn, headers, body) -> H3Message ! H3Error` | Sends a request on `conn`, a connection from `net.connect_quic(address, ["h3"])` (`headers` start with `:method`, `:scheme`, `:authority`, `:path`), and reads the response, held to the default `FetchLimits` as `http.get3` holds one (below) |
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

`std.http.hpack` compresses HTTP/2 headers (RFC 7541), for `std.http` and for programs that speak HTTP/2 themselves ([decision 0022](../../decisions/0022-http2-and-http3.md)). Each side of a connection keeps a table of recent headers; decoding a block gives its headers and the table for the next block.

| Function | Gives |
|---|---|
| `hpack.new_table(limit) -> HeaderTable` | An empty table of at most `limit` bytes (HTTP/2 starts with 4096) |
| `hpack.decode(block, table) -> Decoded ! HpackError` | `Decoded(headers: [Header], table: HeaderTable)`; `Malformed(reason)` for a broken block |
| `hpack.encode(headers) -> Bytes` | A block for each `Header(name:, value:)`, names in lower case: a header the static table holds whole is its index, one whose name it holds is that index and the value, and text is Huffman-coded where that is shorter. It adds nothing to the dynamic table, so it needs no table of its own |
| `hpack.huffman(data) -> Bytes ! HpackError` | Decodes Huffman-coded text (RFC 7541 appendix B); QPACK uses the same code |

```kavach
const block = hpack.encode([Header(name: "content-type", value: "text/plain")])
const d = try hpack.decode(block, hpack.new_table(4096))
print(d.headers[0].value)              // text/plain
```

**Serving HTTP/3.** `http.serve(listener, handler, cert: cert, key: key, http3: true)` answers HTTP/3 as well, with the same handler: HTTP/1.1 and HTTP/2 on `listener` (TCP), and HTTP/3 over QUIC (`net.listen_quic`, 14.10) on UDP at the same address and port number, offering `h3`. The program sees the same `Request` and `Response` on all three ([decision 0022](../../decisions/0022-http2-and-http3.md)). QUIC always runs over TLS 1.3, so `cert` and `key` (PEM text, as `net.listen_tls` takes them; `key` takes a secret) prove the server's identity; the TCP side is the program's listener, plain or TLS (`net.listen_tls` with the same certificate and `protocols: ["h2", "http/1.1"]`, since browsers move to HTTP/3 only from `https://`).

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

A request's body is read as over HTTP/1.1 (*Large bodies*, above): up to `buffered_body` whole into `r.body`, and a larger one, by its `content-length`, left for the handler to read with `r.read_body()`, the bytes of its DATA frames as they come, other frames left out. A `content-length` past `max_body_bytes` gets 413 before the body is read; a body without one is read whole. A read fails when the client ends its stream before the length it gave, or sends more than that. A body the handler doesn't read to its end is read and dropped after the answer, so the connection's other requests go on (for a maintainer's review).

When the client closes its connection, or the connection is lost, the handlers of its requests still being answered are cancelled (9.6), as over HTTP/1.1 (*A client that leaves*, above), and no answer is sent. A handler reading its body is watched too, as the watch reads no stream (for a maintainer's review). A client that resets one request's stream alone is not watched yet.

On a stop signal, new HTTP/3 connections are closed at once. Each open one is told with `GOAWAY` on its control stream (RFC 9114 5.2), naming the first request stream it won't answer, so the client sends its later requests on a new connection; the requests under way finish, then the connection closes, within the same `drain_timeout`.

**Mutual TLS over HTTP/3.** With `clients` (PEM certificates), every HTTP/3 client must present a certificate signed by one of them, as `net.listen_quic` asks it (14.10); a client without one fails its handshake and never reaches the handler. `clients` is for the QUIC side only: the TCP side asks for certificates when its listener does, so give `net.listen_tls` the same `clients`. A client proves who it is with `cert` and `key` on `net.connect_quic`.

```kavach
const ca = try fs.read_text("clients-ca.pem")
const listener = try net.listen_tls("0.0.0.0:8443", cert, key, protocols: ["h2", "http/1.1"], clients: ca)
try http.serve(listener, hello, cert: cert, key: key, http3: true, clients: ca)
```

**A client that remembers.** `http.new_client(limits: FetchLimits = FetchLimits(), roots: String = "") -> Client` gives a client that keeps what servers tell it between requests. The program holds the `Client` value and passes it where requests are made; there is no hidden cache shared by the whole program, so a new client knows nothing, and a test starts from nothing. Copies of a client share what it learned, as copies of a `Shared` value do (6.2), so tasks can share one.

| Written | Gives |
|---|---|
| `http.new_client(limits:, roots:) -> Client` | A client whose every response is held to `limits`, checking servers' certificates as `net.connect_tls` does with `roots` (a private authority's PEM certificates, or `"system"`, 14.10), over TCP and QUIC alike |
| `c.get(url)`, `c.post(url, body) -> Response ! HttpError` | `GET url`, or `POST url` with `body`, through `c` |
| `c.request(method, url, headers: [Header] = [], body: Bytes = Bytes([])) -> Response ! HttpError` | Any method, as `http.request` sends it, through `c` |

What a client remembers is where an `https://` server says it also speaks HTTP/3: its `alt-svc` header (RFC 7838), such as the `alt-svc: h3=":8443"` that `http.serve` sends. The client's later requests to the same origin (scheme, host and port) go over HTTP/3, to that port on the same host, with any method, headers and body, each response held to the client's limits as `http.get3` holds one. The next `alt-svc` from that origin replaces what was remembered: `alt-svc: clear`, or one with no `h3` alternative on the same host, makes the client forget it. An alternative on another host (`h3="other.example.com:443"`) is not used yet, and neither are `ma` and `persist`: what is remembered stays until it is replaced or fails.

When connecting over QUIC fails (UDP blocked, nothing listening), the client forgets the alternative and sends the request over TCP, as RFC 7838 asks; nothing was sent yet, so nothing is sent twice. A request that fails after it was sent over HTTP/3 fails, as it may have reached the server, and the alternative is forgotten too, so the next request goes over TCP. An `http://` URL always goes over TCP. `http.get`, `http.request` and the other calls never move to HTTP/3: they keep nothing.

```kavach
const web = http.new_client()
const first = try web.get("https://example.com/")      // over TCP; it says `alt-svc: h3=":443"`
const second = try web.get("https://example.com/news") // over HTTP/3
```

## Open questions

- HTTP/3, the rest: WebSockets over HTTP/3 (RFC 9220) and server-sent events, QPACK's dynamic table, a handler cancelled when its client resets one request's stream (not the connection), and each try on a QUIC connection pumping every connection of its listener, which costs more as connections grow.
- A `Client`'s rest: keeping its connections open for its next requests (HTTP/1.1, HTTP/2 and QUIC; `h3.request` already carries several on one QUIC connection), alternatives on another host, `ma` and `persist`, and a shorter wait for an alternative that doesn't answer (today QUIC's handshake deadline).
