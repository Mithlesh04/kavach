# 14.11.7 Limits and safety

What a server and a client hold the other side to: `ServeLimits`, `FetchLimits`, and what a request or a response may hold.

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

**What a request may hold.** A request's method and headers often come from outside too, so they can't add a line either. A method must be an HTTP token (RFC 9110 5.6.2): one or more ASCII letters, digits and ``!#$%&'*+-.^_`|~``. So must a header's name. A header's value must not hold a CR, LF or NUL; a tab and characters past ASCII are fine. Anything else fails with `BadMessage` before anything is sent: in `http.request` and a session's `s.request`, over HTTP/1.1 and HTTP/2 alike (HTTP/2 sends header names in lower case). The same rule holds for the other text a caller gives that becomes a line: the `content_type` of a `FormField`, the `last_event_id` of `http.event_source`, and the `protocols` of `http.websocket_connect`, each of which must be a token. The other calls choose their method and headers themselves.

```kavach
const id = `7\u{D}\nx-admin: yes`
match http.request("GET", "http://127.0.0.1:8080/", headers: [Header(name: "x-id", value: id)]) {
    ok(r) => print(r.status),
    err(e) => print(e),        // BadMessage(reason: "the value of header x-id holds a CR, LF or NUL")
}
```

**What a response may hold.** `http.serve` holds a handler's response to the same rule, so text a handler copies into a header (a name from the request, a redirect's `location`) can't add a line to its answer (response splitting). A response with a header whose name isn't a token, or whose value holds a CR, LF or NUL, is not sent: the client gets 500 in its place, over HTTP/1.1 and HTTP/2 alike, as for a handler that panics. The server logs why at `error` (14.12), as `BadResponse(reason: "the value of header location holds a CR, LF or NUL")`.

The server sends a response's header names in lower case, whatever case the handler wrote them in. So a `Content-Length` from a handler is its `content-length`, and the answer still carries one length at most (*`HEAD` and the length*, [14.11.2](02-server.md)).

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

**A client's limits.** A server can be broken or hostile too: one that sends headers or a body without end would make a client read until its memory runs out. So every response a client reads is held to `FetchLimits`, whose fields have safe defaults, as a server is held to `ServeLimits`: `http.get(url)` is already protected. `http.request` and `http.open` take `limits:` for the calls that need more; `http.get`, `http.post` and the JSON calls use the defaults. A maintainer kept these defaults (2026-11-29).

```kavach
pub type FetchLimits {
    pub max_header_bytes: Int = 65_536     // a response's status line and headers
    pub max_body_bytes: Int = 10_000_000   // a response's body; refused by `content-length` before it is read
    pub max_redirects: Int = 10            // redirects followed (14.11.11)
    pub connect_timeout: Duration = 10.seconds
    pub read_timeout: Duration = 30.seconds
    pub total_timeout: Duration? = none
}

const dump = try http.request("GET", "https://example.com/dump.tar", limits: FetchLimits(max_body_bytes: 500_000_000))
```

A response past a limit fails with `TooLarge(field:, limit:)`, naming the `FetchLimits` field to raise and its value, as soon as it is known: a `content-length` larger than `max_body_bytes` before the body is read, a body without one once more than that has come. A chunked body counts as it comes on the wire, chunk sizes included, until its last chunk, as `http.serve` counts one. The connection is closed; a session's next request then fails. An HTTP/2 answer is held to both: its body to `max_body_bytes`, and its headers to `max_header_bytes`, each header block counted as it comes, HEADERS and CONTINUATION frames by their lengths, and the headers in it as HTTP/1.1 writes them (`name: value` and a line end), so a short block that names one long entry of the HPACK table many times is refused too. An HTTP/3 answer (`http.get3`) is held to both, each frame counted by the length it declares as soon as that has come: DATA frames, their type and length included, toward `max_body_bytes`, and every other frame toward `max_header_bytes`. `http.websocket_connect` holds the server's answer to the default `max_header_bytes`, and each message it receives to the default `max_body_bytes`, as a server holds a WebSocket's messages to its `max_body_bytes`.

A client reads a response's body, and a WebSocket's messages, in time in proportion to their size, however many pieces or frames they come in: what has come is never copied again for each new piece.

So does a reader of HTTP/2 bodies on a connection that carries several streams at once: `http.serve` reading a request's body, `h2.next` a request's, and an `H2Client` ([14.11.4](04-http2.md)) each answer, the bytes of each stream kept apart as they come and joined in order once its message is whole.
