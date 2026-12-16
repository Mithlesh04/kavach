# 14.11.11 What a client does around a request

What `std.http`'s client (14.11) does around each request: it follows redirects, holds each request to its timeouts, decodes a compressed body, goes through a proxy when told to, and a `Client` keeps its connections open for its next requests. Retries and the `authorization` headers are functions of their own. All of it is written in Kavach (`stdlib/http/policy.kav`, `proxying.kav` and `sending.kav`), with the defaults of [decision 0244](../../../decisions/0244-http-client-defaults.md).

| Function | Gives |
|---|---|
| `http.basic(user, password) -> Header` | `authorization: Basic …`, the user and password in base64 (RFC 7617). `user` holds no `:` (a `require`). `password` takes a secret (8.7) |
| `http.bearer(token) -> Header` | `authorization: Bearer …` (RFC 6750), as it is given: an empty `token` gives `Bearer ` with nothing after it. `token` takes a secret |
| `http.retrying(method, call, retry: Retry = Retry()) -> Response ! HttpError` | `call()`'s response, `call` run again while it fails as `retry` says (below). Needs `Clock`, for the waits |
| `http.retry_after(value, now) -> Duration?` | How long a `retry-after` header's `value` asks to wait, at the moment `now` (milliseconds since 1970, `time.now_ms()`): seconds, or an HTTP date; `none` for anything else |
| `http.proxy_from_env() -> Proxy` | The proxies the environment names (below). Needs `Env` |

`http.request` and `http.new_client` take `proxy: Proxy? = none` after their other arguments, and `http.request`, a `Client`'s `request` and `http.post_multipart` take `on_progress: fn(FetchProgress)? = none` (*Progress*, below).

## Redirects

`http.get`, `http.post`, `http.request`, the JSON calls and a `Client` follow a redirect, as browsers and `fetch` do: a `301`, `302`, `303`, `307` or `308` answer with a `location` header is followed to that address, and the answer to the last request is the call's response. A redirect answer without `location` is the response.

- **The method.** After a `303`, the next request is a `GET` with no body (a `HEAD` stays a `HEAD`). After a `301` or a `302`, a `POST` becomes a `GET` with no body, as browsers do; other methods stay. After a `307` or a `308`, the method and the body stay. A request that loses its body loses its `content-type` too.
- **Where.** `location` may be a whole `http://` or `https://` URL, `//host/path`, a path from the root (`/home`), a query (`?page=2`), or a path beside the current one (`next`, from `/a/b` to `/a/next`). It is held to the rules of a URL (14.11): any other scheme, or a URL the client refuses, fails with `BadUrl`.
- **Another origin.** When the scheme, host or port changes, `authorization`, `proxy-authorization` and `cookie` are not sent on: a token meant for one server never reaches another.
- **How many.** `FetchLimits.max_redirects` (10) redirects are followed. An eleventh fails with `TooLarge(field: "max_redirects", limit: 10)`. `max_redirects: 0` follows none: a redirect then comes back as it is, with its `location`.

```kavach
const page = try http.get("http://127.0.0.1:8080/old")          // the answer of /new
const raw = try http.request("GET", "http://127.0.0.1:8080/old", limits: FetchLimits(max_redirects: 0))
print(raw.header("location") ?? "")                              // /new
```

A session (`http.open`) follows none: its connection reaches one server.

## Timeouts

Three `FetchLimits` fields hold a request to its time:

```kavach
pub type FetchLimits {
    // … max_header_bytes and max_body_bytes (14.11)
    pub max_redirects: Int = 10
    pub connect_timeout: Duration = 10.seconds   // connecting, TLS included
    pub read_timeout: Duration = 30.seconds      // each wait for the server's next bytes
    pub total_timeout: Duration? = none          // the whole call, redirects included
}

const r = try http.request("GET", url, limits: FetchLimits(connect_timeout: 2.seconds, total_timeout: 10.seconds))
```

Past one, the call fails with `Network(error: TimedOut(address:))`, naming the server's address, and the connection is closed.

- **`connect_timeout`** limits making the connection.
- **`read_timeout`** limits each wait for more bytes, not the whole body. A large download that keeps coming is never cut off by it.
- **`total_timeout`** limits the whole call, with every redirect and connection. `none` sets no such limit.

Which limits hold depends on the protocol the connection speaks:

| | HTTP/1.1 | HTTP/2 and HTTP/3 |
|---|---|---|
| Making the connection | `connect_timeout`, `total_timeout` | `connect_timeout`, `total_timeout` |
| Sending the request and waiting for the answer | `read_timeout` for each wait, `total_timeout` | Neither yet: each wait has the network's own limit of 30 seconds (14.10) |

An `https://` server may choose HTTP/2 by itself. To hold such a call to a time whatever the protocol, put `.timeout(d)` on it (below). When a `Client` can't connect over HTTP/3 in time, it sends the request over TCP. A session (`http.open`) speaks HTTP/1.1, and holds each of its requests to `read_timeout`.

`.timeout(d)` on the call (9.6) is a time limit too, `http.get(url).timeout(5.seconds)`, but it fails with the `Error` of a task that ran out of time, not an `HttpError`.

## Compressed bodies

A request whose headers don't name `accept-encoding` says `accept-encoding: gzip, br, zstd`, and an answer in one of those (`content-encoding`) is decoded with `std.compress` (14.21) before the call gives it. The response then has no `content-encoding` and no `content-length` header, as its body is no longer what they described. The decoded body is held to `max_body_bytes`: a small body that would grow past it (a "zip bomb") fails with `TooLarge(field: "max_body_bytes", limit:)` without being decoded further. A body that isn't what its `content-encoding` says fails with `BadMessage`. An answer in an encoding not asked for is given as it came.

A request that names `accept-encoding` itself gets the body as it came, so `accept-encoding: identity` turns decoding off. A session sends only the headers it is given, and decodes nothing.

## Retries

`http.retrying(method, call)` runs `call` again when it fails with a `Network` error (but `Denied`) or answers with a status in `retry.statuses`, until `retry.attempts` tries are made. Then it gives the last response or fails with the last error. A request with a method that isn't idempotent (RFC 9110 9.2.2: anything but `GET`, `HEAD`, `OPTIONS`, `TRACE`, `PUT` and `DELETE`) is tried once, as it may have reached the server, unless `any_method` is `true`. The first try is always made: `attempts` of 0 or less is the same as 1.

```kavach
pub type Retry {
    pub attempts: Int = 3                         // tries in all, the first included
    pub wait: Duration = 250.ms                   // before the second try; each next wait is twice as long
    pub most_wait: Duration = 30.seconds          // the longest wait
    pub statuses: [Int] = [429, 502, 503, 504]
    pub any_method: Bool = false
}

const page = try http.retrying("GET", () => try http.get(url))
const made = try http.retrying("POST", () => try http.post(url, order), retry: Retry(any_method: true, attempts: 5))
```

Each wait is up to a quarter longer than the doubling gives, taken from the clock's milliseconds, so clients that failed together don't all try again at once. An answer with `retry-after` waits as long as it asks instead; one asking more than `most_wait` is given back at once. `http.retry_after(value, now)` reads the header: a number of seconds (`120`), or an HTTP date (`Sun, 06 Nov 1994 08:49:37 GMT`, RFC 9110 5.6.7), the wait until then, and no less than nothing.

## Authorization

```kavach
const r = try http.request("GET", url, headers: [http.basic("anna", try env("API_PASSWORD"))])
const s = try http.request("GET", url, headers: [http.bearer(try env("API_TOKEN"))])
```

`password` and `token` are `secret` parameters (decided by a maintainer, 2026-12-16), so a key read with `env` goes in as it is, with no `reveal`. The header is sent like any other. A redirect to another origin drops it (above).

**A header with a credential hides its value.** A `Header` named `authorization`, `proxy-authorization`, `cookie` or `set-cookie`, in any case, shows its value as `<secret>` wherever a value is shown: `print`, `debug`, text, logs, a failed `assert`, a dry run and the audit log, and inside a `Request`, a `Response` or a list. Other headers show their value.

```kavach
const h = http.bearer(try env("API_TOKEN"))
print(h)                                     // Header(name: "authorization", value: <secret>)
print([Header(name: "accept", value: "*/*")])   // [Header(name: "accept", value: "*/*")]
```

`Header`'s fields are not `secret`, as most headers hold nothing to hide and every program that reads one would need `reveal` (for a maintainer's review). So `h.value`, and `r.header("authorization")` in a handler, are plain text: a program that prints them, or writes the `Header` as JSON, shows the credential. Keep what a handler takes from one in a `secret` parameter or field:

```kavach
fn user_of(secret token: String) -> User? { … }

const who = user_of((r.header("authorization") ?? "").remove_prefix("Bearer "))
```

## Proxies

A `Proxy` names where requests go instead of straight to the server:

```kavach
pub type Proxy {
    pub http: String = ""      // for `http://` URLs: `http://host:port`, `user:password@` before the host when it asks
    pub https: String = ""     // for `https://` URLs, the same way
    pub skip: [String] = []    // hosts reached straight
}

const via = Proxy(http: "http://proxy.local:3128", https: "http://proxy.local:3128", skip: ["internal.shop"])
const r = try http.request("GET", "https://example.com/", proxy: via)
const web = http.new_client(proxy: http.proxy_from_env())
```

- **`http://` URLs** go to the proxy with the whole URL in the request line (`GET http://example.com:80/ HTTP/1.1`, RFC 9112 3.2.2).
- **`https://` URLs** go through a tunnel: the client asks the proxy for `CONNECT example.com:443`, and once it answers 2xx, speaks TLS with the server through it, the server's certificate checked as without a proxy. The proxy sees only where the client connects, never what is sent. Any other answer fails with `Network(error: Failed(address:, reason: "the proxy answered 407 to CONNECT"))`, naming the proxy.
- **The proxy's own password**, written `http://user:password@proxy:3128` (each part percent-decoded), goes to the proxy as `proxy-authorization: Basic …`, never to the server.
- A proxy's URL may leave out `http://`; it must not say `https://` or anything else, and its rules are a URL's (14.11): `BadUrl` otherwise. `""` sends those URLs straight.
- **`skip`** names hosts reached straight: a name matches itself and the names under it (`shop.local` matches `api.shop.local`; a leading `.` or `*.` is the same), an entry with a port only that port, and `*` every host. Names are compared in any case.
- A `Client` with a proxy never moves to HTTP/3: QUIC doesn't go through an HTTP proxy.

`http.proxy_from_env()` reads `http_proxy`, `https_proxy` and `no_proxy`, each also in capitals when the small one isn't set; `no_proxy` is a list split at commas. While the program serves a CGI request (`REQUEST_METHOD` is set), `HTTP_PROXY` in capitals is not read: there a client could set it with a `proxy:` header ("httpoxy"). On Windows the two spellings are one variable, so this can't protect a CGI program there: give it a `proxy` of its own. Environment variables are secrets (10.13): the proxies' URLs are revealed into the `Proxy` (for a maintainer's review). Nothing reads them unless the program calls it.

## A client's connections

A `Client` (14.11) keeps its HTTP/1.1 connections open for its next requests to the same origin, instead of one connection per request ([decision 0244](../../../decisions/0244-http-client-defaults.md)): it sends no `connection: close`, and after an answer whose end it knew (by `content-length`, chunks, or a status without a body) that didn't say `connection: close`, it keeps the connection. The next request to that origin takes it, and copies of the client share them, as they share what they learned.

- **At most 8 idle connections** an origin are kept, and one idle for more than 30 seconds is closed instead of used.
- **Only `GET`, `HEAD`, `OPTIONS`, `TRACE`, `PUT` and `DELETE` reuse one.** A server may close an idle connection just as a request goes out. Then the request is sent once more on a new connection, which is safe only for an idempotent method; other methods always open a new connection, which is kept after it if it may be.
- A connection whose answer failed, broke a limit or was cut off is closed. An HTTP/2 connection (TLS chose `h2`) serves one request and is closed, as from `http.request`.

`http.get`, `http.request` and the other functions keep nothing: each call has a connection of its own, closed after it.

```kavach
const web = http.new_client()
for id in 1..100 {
    const r = try web.get(`http://127.0.0.1:8080/items/{id}`)    // one connection for all 99
}
```

## Progress

With `on_progress`, a program hears how far a request has come, for a progress bar or a log line: the function is called with a `FetchProgress` after each piece of the body is sent (at most 64 KB each) and after each piece of the answer's body has come.

```kavach
pub type FetchProgress {
    pub sent: Int = 0             // bytes of the request's body sent
    pub to_send: Int? = none      // all of them; `none` for `post_multipart`, whose files are read as they are sent
    pub received: Int = 0         // bytes of the answer's body that came
    pub to_receive: Int? = none   // the answer's `content-length`; `none` without one
}

const show = (p: FetchProgress) => print(`{p.received / 1_000} of {(p.to_receive ?? 0) / 1_000} KB`)
const dump = try http.request("GET", "https://example.com/dump.tar", limits: FetchLimits(max_body_bytes: 500_000_000), on_progress: show)
```

The bytes are those on the wire: a compressed body's before it is decoded, a chunked one's with its chunk sizes. Over HTTP/3 `to_receive` is always `none`. Each request of a call counts from 0, so a redirect starts again. The function runs on the request's own task, between two pieces, so a slow one slows the request down; to stop a request, cancel its task (9.6).

A body over 64 KB is sent in pieces over HTTP/1.1 whether or not `on_progress` is given, each held to `read_timeout`: a long upload that keeps moving is not cut off.

## Open questions

- SOCKS5 proxies (`socks5://` in `http_proxy`), and a proxy reached over TLS (`https://` proxy URLs).
- Keeping HTTP/2 and QUIC connections in a `Client`, and each wait of an HTTP/2 or HTTP/3 answer held to `read_timeout`.
- The final URL after redirects, on the `Response`.
