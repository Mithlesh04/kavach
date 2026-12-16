# 14.11.4 HTTP/2

HTTP/2 served by `http.serve`, `std.http.h2` for programs that speak it themselves, and `std.http.hpack`.

`http.serve` answers HTTP/2 too, from a client that starts with the HTTP/2 preface without TLS ("prior knowledge", as services calling each other do). It answers that connection's requests at once, as they arrive: each stream's `handler` runs in a task of its own, so one slow handler holds up no other, and each response is sent when it is ready. At most 100 streams are answered at once on a connection, which the server tells the client (`SETTINGS_MAX_CONCURRENT_STREAMS`); a client with more streams open than that is cut off, its connection closed. A handler that panics gets 500. The program sees the same `Request` and `Response` either way.

The same `ServeLimits` hold over HTTP/2, counted together with HTTP/1.1's connections and requests in flight. A request's headers are counted as a client counts an answer's (HEADERS and CONTINUATION frames by their lengths, and the headers in them as HTTP/1.1 writes them): past `max_header_bytes` they get 431. A body larger than `max_body_bytes`, by its `content-length` or as it comes, gets 413. A request must come whole within `header_timeout` from its first frame, plus the time `min_body_rate` gives its body, or it gets 408. Each of these is answered on its stream without running the handler, and the connection is then closed, as an HTTP/1.1 one is. Past `max_in_flight` a request gets 503 with `retry-after`, and a connection with no request coming or being answered for `idle_timeout` is closed.

```kavach
const limits = ServeLimits(max_header_bytes: 200, max_body_bytes: 10)
const server = spawn http.serve(listener, handler, limits: limits)
// An HTTP/2 POST with a body of 50 bytes: `:status` 413, and the connection closed
```

`std.http.h2` has the parts, for programs that speak HTTP/2 themselves (gRPC, for one). A message is `H2Message(stream: Int, headers: {String: String}, body: Bytes, trailers: {String: String})`, with the pseudo-headers (`:method`, `:path`, `:status`, …) among its headers, and in `trailers` the header fields sent after the body. They are kept apart, so what comes after a body never adds a header. What is sent is a list of `Header(name:, value:)` in every function below, in the order given. A name received more than once holds its values joined with `, ` (for a maintainer's review), but `cookie`, whose parts are joined with `; ` (RFC 9113 8.2.3), and `set-cookie`, whose values are joined with a line end (`\n`), as their dates hold commas. A `Response` from `http.request` has each `set-cookie` as a header of its own, over every version of HTTP. Flow control is handled: a large body waits for the other side's window. Server push is never used, and stream priorities are ignored.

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
| `h2.begin(conn, headers) -> Link ! H2Error` | Opens a request on stream 1 of a new connection and leaves the stream open: `send_data` sends the body piece by piece while `pull` reads the answer as it arrives |
| `h2.pull(link) -> Pulled ! H2Error` | The next piece of the answer on stream 1: `Pulled(link:, data:, ended:, trailers:)`. It waits until bytes arrive or the answer ends; then `ended` is true, and `trailers` holds the answer's headers and trailers together, as an answer with no body has only headers |
| `h2.send_data(link, stream, data, end) -> Link ! H2Error` | Sends `data` on `stream`; `end: Bool` ends this side of the stream |
| `h2.send_headers(link, stream, headers) -> Link ! H2Error` | Sends a response's headers and leaves the stream open |
| `h2.send_trailers(link, stream, trailers) -> Link ! H2Error` | Sends header fields after the body, ending the stream. The body may be empty: `send_headers`, then `send_trailers` |
| `h2.watch(link) -> H2Watched ! H2Error` | The server side piece by piece: `H2Watched(link:, event:)`, where the event is `StreamOpened(stream, headers)` as soon as a request's headers arrive, `StreamData(stream, data)` as its body arrives, `StreamEnded(stream)`, or `ClientDone`. A server uses `watch` or `next`, not both |

`H2Error` is `Network(error: NetError) | Protocol(reason: String) | Reset(stream: Int, code: Int)`. A send on a stream the other side reset fails with `Reset` when it waits for that side to take more, with `Protocol` when the connection closed while it waited, and with `Network` when the write itself fails; a small one may be sent without either being seen.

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

`std.http.hpack` compresses HTTP/2 headers (RFC 7541), for `std.http` and for programs that speak HTTP/2 themselves ([decision 0022](../../../decisions/0022-http2-and-http3.md)). Each side of a connection keeps a table of recent headers; decoding a block gives its headers and the table for the next block.

| Function | Gives |
|---|---|
| `hpack.new_table(limit) -> HeaderTable` | An empty table of at most `limit` bytes (HTTP/2 starts with 4096) |
| `hpack.decode(block, table) -> Decoded ! HpackError` | `Decoded(headers: [Header], table: HeaderTable)`; `Malformed(reason)` for a broken block. `table.entries` is the headers the table holds (`[Header]`), the newest last, `table.size` the bytes they count for, and `table.limit` the most it may |
| `hpack.encode(headers) -> Bytes` | A block for each `Header(name:, value:)`, names in lower case: a header the static table holds whole is its index, one whose name it holds is that index and the value, and text is Huffman-coded where that is shorter. It adds nothing to the dynamic table, so it needs no table of its own |
| `hpack.huffman(data) -> Bytes ! HpackError` | Decodes Huffman-coded text (RFC 7541 appendix B); QPACK uses the same code |

```kavach
const block = hpack.encode([Header(name: "content-type", value: "text/plain")])
const d = try hpack.decode(block, hpack.new_table(4096))
print(d.headers[0].value)              // text/plain
```
