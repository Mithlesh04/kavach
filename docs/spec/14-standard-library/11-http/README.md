# 14.11 std.http

HTTP/1.1, HTTP/2 and HTTP/3 clients and servers, written in Kavach on top of `std.net` (`stdlib/http/`), behind `Net` ([decision 0022](../../../decisions/0022-http2-and-http3.md)).

What a handler calls to answer as browsers and caches expect (compression, cookies, `304`, ranges, a folder of files, CORS) is in [14.11.8](08-serving.md).

```kavach
pub type Request { method: String, path: String, query: String = "", headers: [Header], body: Bytes, stream: BodyStream? = none, peer: String = "", client_cert: ClientCert? = none }
pub type Response { status: Int, headers: [Header], body: Bytes, stream: Stream<Bytes>? = none, file: String? = none, take_over: TakeOver? = none }
pub type HttpError = Network(error: NetError) | BadUrl(url: String) | BadMessage(reason: String) |
    Status(code: Int) | BadJson(error: JsonError) | TooLarge(field: String, limit: Int)
```

A served request's `path` is the path alone, without the `?query`: `GET /search?q=tea` reaches the handler with `r.path == "/search"`. Its `query` is the text after `?`, as sent, and `""` when there is none: here `r.query == "q=tea"`. `http.parse_query(r.query)` splits it into its names and values, decoded ([14.11.3](03-forms-and-urls.md)).

A served request's `peer` is the address of whoever opened the connection (`conn.peer()`, 14.10), for limits per client; behind a proxy it is the proxy's, so trust a forwarded address only from a proxy you list. A request made by hand has `""`. With mutual TLS, `r.client_cert` holds the names on the client's certificate (`conn.client_cert()`, 14.10), for allowing callers by name; `none` otherwise.

The server sets the other fields; a program rarely writes them itself. A request's `stream` holds a body too large to read whole, which `r.read_body()` reads (*Large bodies*, [14.11.2](02-server.md)). A response's `stream` is sent after `body` (*Large bodies*), `file` is the file `http.file` sends, and `take_over` is what runs on the connection after the head, set by `http.websocket` and `http.events`.

Headers are a list of `Header(name:, value:)` in the order they are sent, names in lower case, and a name may come more than once: two `set-cookie` lines stay two headers, never one value. `r.header(name)` gives the first value of a name (`String?`, the name in any case), and `r.headers_named(name)` all of them, in order and in any case too; a `Request` and a `Response` have both ([decision 0087](../../../decisions/0087-http-headers-and-server-limits.md)).

Every type that `std.http`'s functions take or give can be named by `use`, as 14.1 says of any module's types: `use std.http.{Header, Proxy, FormPart}`.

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
| `http.request(method, url, headers: [Header] = [], body: Bytes = Bytes([]), limits: FetchLimits = FetchLimits(), roots: String = "", proxy: Proxy? = none, on_progress: fn(FetchProgress)? = none) -> Response ! HttpError` | Any method, with the headers given and a body: a form post with basic auth, a bearer token, `PUT`, `PATCH`, `DELETE`, `if-none-match`. HTTP/2 when the server offers it with TLS, else HTTP/1.1; `host`, `content-length` and `connection` are the client's own, so ones given are left out. The response is held to `limits` ([14.11.7](07-limits-and-safety.md)). An `https://` server's certificate is checked as `net.connect_tls` checks it with `roots` (a private authority's PEM certificates, or `"system"`, 14.10) |
| `http.get3(url, roots: String = "") -> Response ! HttpError` | `GET url` over HTTP/3, the server's certificate checked as `net.connect_quic` checks it with `roots` |
| `http.open(url, limits: FetchLimits = FetchLimits(), roots: String = "", jar: CookieJar? = none) -> Session ! HttpError` | A session: one HTTP/1.1 connection to the server of `url` (`http://` or `https://`; the path is not used), kept open for several requests, each response held to `limits`, an `https://` server's certificate checked with `roots` as `http.request` checks it, and its cookies kept in `jar` when given one ([14.11.12](12-kept-cookies.md)) |
| `s.get(path)`, `s.post(path, body) -> Response ! HttpError` | A request on session `s`'s connection, waiting for its response |
| `s.request(method, path, headers: [Header] = [], body: Bytes = Bytes([])) -> Response ! HttpError` | The same as `http.request`, on session `s`'s connection |
| `s.close()` | Closes the session's connection |
| `http.serve(listener, handler, limits: ServeLimits(), cert: String = "", key: String = "", http3: Bool = false, clients: String = "") ! NetError` | Serves HTTP on `listener`: each connection in a task of its own, on any core (`spawn cores`, 9.8), its requests answered by `handler: fn(Request) -> Response`, each client held to `limits` ([14.11.7](07-limits-and-safety.md)). With `http3: true`, HTTP/3 too, on the same port number ([14.11.5](05-http3.md)). It runs until the function that called it returns, which cancels it (9.2) |
| `http.text(status, body) -> Response` | A response with text |
| `http.get_json<T>(url) -> T ! HttpError` | `GET url`, the response's JSON body decoded into a `T` (`json.decode<T>`, 2.12) |
| `http.post_json<T>(url, body) -> T ! HttpError` | `POST url` with the `Json` value `body`, the response's JSON decoded into a `T` |
| `http.json_response(status, value) -> Response` | A response with the `Json` value `value` (write `json.of(order)` for a typed value) |
| `http.read_json<T>(request) -> T ! JsonError` | A request's JSON body decoded into a `T`, fields `T` doesn't have skipped (2.12); an empty body is `JsonError.Syntax` |
| `http.percent_encode(text) -> String` | `text` ready for a URL's path segment or query value: each UTF-8 byte but RFC 3986's unreserved characters (ASCII letters, digits, `-`, `.`, `_`, `~`) written `%XX`, in capitals ([14.11.3](03-forms-and-urls.md)) |
| `http.percent_decode(text) -> String ! HttpError` | `text` with each `%XX` turned back into its byte; `BadUrl(url: text)` for a `%` without two hexadecimal digits after it, or bytes that aren't UTF-8 ([14.11.3](03-forms-and-urls.md)) |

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

## Sections

| Section | File |
|---|---|
| 14.11.1 The client | [01-client.md](01-client.md) |
| 14.11.2 The server | [02-server.md](02-server.md) |
| 14.11.3 Forms and URLs | [03-forms-and-urls.md](03-forms-and-urls.md) |
| 14.11.4 HTTP/2 | [04-http2.md](04-http2.md) |
| 14.11.5 HTTP/3 | [05-http3.md](05-http3.md) |
| 14.11.6 WebSockets and events | [06-websockets.md](06-websockets.md) |
| 14.11.7 Limits and safety | [07-limits-and-safety.md](07-limits-and-safety.md) |
| 14.11.8 Answering well | [08-serving.md](08-serving.md) |
| 14.11.9 Testing handlers | [09-testing.md](09-testing.md) |
| 14.11.10 A client for server-sent events | [10-event-source.md](10-event-source.md) |
| 14.11.11 What a client does around a request | [11-around-a-request.md](11-around-a-request.md) |
| 14.11.12 Cookies a client keeps | [12-kept-cookies.md](12-kept-cookies.md) |

## Open questions

- HTTP/3, the rest: WebSockets over HTTP/3 (RFC 9220) and server-sent events, QPACK's dynamic table, a handler cancelled when its client resets one request's stream (not the connection), and each try on a QUIC connection pumping every connection of its listener, which costs more as connections grow.
- A `Client`'s rest: keeping its HTTP/2 and QUIC connections open for its next requests (HTTP/1.1 ones are kept, 14.11.11; `h3.request` already carries several on one QUIC connection), alternatives on another host, `ma` and `persist`, and a shorter wait for an alternative that doesn't answer (today QUIC's handshake deadline).
- Answering well (14.11.8), left: precompressed files next to the original (`app.js.br`, `app.js.gz`), sent by `from_dir` in place of compressing each time; `if-match` and `if-unmodified-since` (`412 Precondition Failed`), for writes that must not overwrite another's change; several ranges in one answer (`multipart/byteranges`); signed or encrypted cookie values (with `std.crypto`); a framework can add them; compressing a streamed response (a `stream` or a `file`) as it is sent.
- Server-sent events and WebSockets over HTTP/2 and HTTP/3 (14.11.6, 14.11.10).
