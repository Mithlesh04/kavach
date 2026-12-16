# 0300. HTTP bodies in pieces: made by a function, read ahead by a task

- **Status:** Proposed
- **Date:** 2026-12-16
- **Changes:** spec [14.11.2](../spec/14-standard-library/11-http/02-server.md) (large bodies, pieces made over time); `stdlib/http/streaming.kav` (new), `server.kav`, `h2serving.kav`, `h3serving.kav`; builds point 3 of [decision 0248](0248-http-tests-and-live-connections.md)

## Context

A response's `stream` takes any `Stream<Bytes>` (2.22), but a handler could only give a file, a list or `r.body_chunks()`: a task that makes pieces can't outlive the handler that spawns it (9.2). And `r.read_body()` read the connection itself, so the network waited while the handler worked on a piece, and the handler waited while the next one came.

## Decision

1. **`http.pieces(next)`** gives a `Stream<Bytes>` whose items `next: fn() -> Bytes? ! Error` gives until `none`. It stands on the hook [decision 0232](0232-streams-the-runtime-makes.md) made for `r.body_chunks()`.
2. **A `next` that fails cuts the response off** so that the client sees it: no last chunk over HTTP/1.1, a reset over HTTP/2, the connection closed over HTTP/3 (`std.net` can't reset one QUIC stream). The sending runs in a task of its own, so a panic there no longer takes the connection's task with it.
3. **A task of the server's reads a large body ahead** into a channel of one place, so at most one piece waits there and one in the task's hand. `r.read_body()` takes from the channel; `r.body_chunks()` is still a stream over it.

## Consequences

- One function serves HTTP/1.1, HTTP/2 and HTTP/3, `HEAD` and `http.call`, with nothing new in the runtime.
- A slow client slows `next` down: nothing piles up.
- A large upload needs memory for three pieces (192 KB at most) instead of one.
- A handler still can't be told that the client left between two pieces; the next write finds out.

## Alternatives considered

- **A function that is given something to send to** (`http.streamed(out => { try out.send(piece) })`), as `http.events` has: it reads well for a loop, but the response would hold a function and no `stream`, and each protocol, `HEAD`, `http.call` and compression would need a second way to read a body. A `next` fits the one there is.
- **A general `Stream.from(next)` for every program**: 0232 left it out, as the language doesn't have it yet; this one is HTTP's.
- **`next` without an error**: a source that breaks would have to end the body as if it were whole, or panic.
- **More than one piece ahead**: more memory for each upload; the system's own buffers hold more already.
