# 14.11.2 The server

How `http.serve` answers: on every core, large bodies in pieces, `HEAD`, traces and stopping.

`http.serve` spreads its connections over every core of the machine: each connection's task is spawned with `spawn cores` (9.8), so in native code (`run --native` and `kavach build`) handlers run at once on all cores, and the interpreter answers them on one core, in turn, with the same responses. A handler is a function value, so it shares nothing with the others but what it reaches through a `Shared` value (6.2) or a channel. What handlers print keeps the order `spawn cores` tasks keep ([decision 0049](../../../decisions/0049-tasks-on-all-cores-keep-the-programs-order.md)): each handler's own lines in the order it prints them, whole. One task accepts the connections and hands each to a core; measured on Windows (24 cores, 32 clients making 200 requests each on kept-open connections), a handler that computes answered in 2.5–3.0 s instead of 18–20 s on one core, and one that does nearly nothing in 131–221 ms instead of 461–633 ms.

**A client that leaves.** While a request is answered, `http.serve` keeps reading its connection, as Go's server does. When the client closes it, the handler's task is cancelled (9.6), so a request nobody waits for stops using the server; no answer is sent. A handler that panics gets 500, and the server goes on. Anything the client sends meanwhile (the next request, sent ahead) is kept for after the answer.

**Large bodies.** A request's body up to `buffered_body` (a `ServeLimits` field, 1 MB) is read whole into `r.body`. A larger one, up to `max_body_bytes`, is left for the handler to read as it comes, a piece at a time, with `r.read_body() -> Bytes? ! NetError` (`none` once it has all come): an upload of any size then needs no more memory than a piece ([decision 0089](../../../decisions/0089-streamed-http-bodies.md)). Such a request's `r.body` is empty. It isn't watched for the client leaving, as its handler reads the connection itself; a read fails when the client goes. A body the handler doesn't read to its end closes the connection after the answer. `r.body_chunks() -> Stream<Bytes> ! NetError` gives the pieces not read yet as a stream (2.22), each as `r.read_body()` gives it, and a body read whole as one piece (none for an empty body).

The server reads a large body ahead of its handler, over HTTP/1.1 and HTTP/3: while the handler works on one piece, a task of the server's reads the next, and holds at most two until the handler takes them ([decision 0300](../../../decisions/0300-http-bodies-in-pieces.md)). A piece that doesn't come within `header_timeout`, or a client that leaves, fails the read that reaches it, and every read after that one too.

A response can be sent as it is read: `Response(status:, headers:, body:, stream:)` takes a `Stream<Bytes>` (2.22) as `stream`, such as `fs.chunks` gives (14.3), a list of pieces, a request's `r.body_chunks()`, or pieces made over time (`http.pieces`, below), and `body` is then sent before it. The response says its length when its headers give `content-length`, and comes in chunks otherwise. `http.file(path) -> Response ! FsError` answers with a file that way, its `content-type` from the file's extension and its `content-length` from its size, so a file of any size is sent without being held in memory. On a plain connection (not TLS, not HTTP/2) on Linux, the system sends it straight from the file to the socket (`sendfile`), with no copy through the program; elsewhere it is read and sent piece by piece. Its `Response` says which file in its `file` field.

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

**Pieces made over time.** `http.pieces(next: fn() -> Bytes? ! Error) -> Stream<Bytes> uses Net` is a `stream` for a response whose pieces don't exist yet: rows as a query gives them, a report as it is worked out, another server's answer passed on. The server calls `next` for a piece, sends it at once, then calls `next` again, until it gives `none`; so a slow client slows `next` down, and nothing piles up in memory. `next` runs after the handler returned, on the connection's task, and keeps what it needs between calls in a `Shared` value or a record that holds one. A `HEAD` request never calls it.

```kavach
fn export(r: Request) -> Response uses Db, Net {
    const page = Shared(0)
    const next = () => {
        const rows = try orders_on(page.update(n => n + 1))
        if rows.is_empty() { return none }
        rows.map(row => `{row.id},{row.total}\n`).join("").bytes()
    }
    Response(status: 200, headers: [Header(name: "content-type", value: "text/csv")], body: Bytes([]), stream: http.pieces(next))
}
```

When `next` fails or panics, the status is gone already, so the body is cut off where it is and the client sees that it isn't whole: over HTTP/1.1 the connection closes before the last chunk, over HTTP/2 the stream is reset (`INTERNAL_ERROR`), and over HTTP/3 the connection closes. The server goes on.

**`HEAD` and the length.** Every answer carries one `content-length` at most. A plain body's is its length; a streamed one's is the handler's `content-length` header, or it comes in chunks without one. `http.serve` answers a `HEAD` request itself: it runs the handler as for `GET` and sends the status and headers alone, never the body, the stream or the file. The length is the handler's `content-length` when it gives one, else the body's when there is no stream, else none; a `HEAD` answer is never chunked. Over HTTP/2 the headers end the stream. So one handler serves both:

```kavach
fn page(r: Request) -> Response uses Fs.read {
    // `HEAD /report.pdf` gets the file's `content-type` and
    // `content-length`, and no bytes of the file.
    http.file("./files/report.pdf") catch e => http.text(404, "no such file")
}
```

A session (`http.open`) reads a `HEAD` answer's head alone, whatever length it names.

**Traces.** `http.serve` runs each handler in a span named by the request's method (`GET`; a router names it with its route, `log.name_span("GET /orders/{id}")`, never the raw path), continuing the trace of the request's W3C `traceparent` header when it has one; `http.request` and the other calls send the current span's `traceparent` (14.12, [decision 0107](../../../decisions/0107-traces-and-metrics.md)). A server the internet reaches directly sets `follow_trace: false` in its `ServeLimits`: each request then starts a trace of its own, so a client can't choose trace ids or join its requests to someone else's trace, as OpenTelemetry advises at a trust boundary.

**Stopping.** `http.serve` holds the program's stop (`cli.on_stop`, 5.8) for `drain_timeout`. On Ctrl+C or `SIGTERM` (how Docker and Kubernetes stop a container), it answers new connections with 503, closes those waiting for their next request, finishes the requests under way, and then lets go, so the program ends without cutting a response off. A second signal ends it at once.
