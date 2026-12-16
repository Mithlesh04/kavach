# 0248. HTTP test helpers, streamed request bodies, an event client and WebSocket control

- **Status:** Proposed
- **Date:** 2026-12-10
- **Changes:** spec [14.11.2](../spec/14-standard-library/11-http/02-server.md) (large bodies), [14.11.6](../spec/14-standard-library/11-http/06-websockets.md#websocket-control) (WebSocket control), new [14.11.9](../spec/14-standard-library/11-http/09-testing.md) and [14.11.10](../spec/14-standard-library/11-http/10-event-source.md)

## Context

`std.http` had a server, clients and WebSockets, but a test of a handler needed `net.listen("127.0.0.1:0")` and `spawn http.serve`. Spec 14.11 marked `r.body_chunks()` and a response's non-file `stream` "not built yet". There was no client for server-sent events, which LLM APIs use. A WebSocket couldn't choose a subprotocol, check an `Origin`, send a close code or a ping, or take handshake headers.

Two rules of the language shape the answers. A task can't outlive the function that spawned it (9.2). And a `Stream<T>` in native code is a reader: a list, a range, a receiver or a file, never a function called for each item (2.22).

## Decision

1. **`http.call(handler, method, target, headers:, body:)`** runs a handler on a request made as the server makes one, with no socket, and gives the response as a client reads it: panics and bad headers give 500, a streamed body is read into `body`, `HEAD` has none.
2. **`http.test_server(handler, run)`** serves on `127.0.0.1:0` while `run` runs, and stops when it returns. A function that returned a running server would break 9.2, so the server lives inside the call. `s.stop()` closes the listener early.
3. *(Not landed: see the note at the end.)* **`r.body_chunks()` is a channel's receiver.** For a body too large to read whole, the server starts a task that reads the body one piece ahead into a channel of one place, and cancels it after the answer. `read_body()` takes from the same channel, so both ways read one body. A failed read ends the stream early (a stream given away has no `try` to fail to, 2.22); `read_body()` still fails with it.
4. **A response's `stream` is a `Stream<Bytes>`**: a file's reader, a list, or `r.body_chunks()`.
5. **`http.event_source(url)`** reads server-sent events by the WHATWG rules, reconnecting with `last-event-id` after `retry`. A failed reconnect fails `next()`, and the next call tries again: the program chooses how long to keep trying.
6. **WebSocket control**: `protocols:` (the server's first that the client offered), `origins:` (an `origin` header must match the request's `host` or be listed; none is accepted), `headers:` on both sides, `ws.close(code, reason)`, `ws.closed()`, `ws.ping()` and `ws.heard_ms()`.

## Consequences

- A handler is tested with one call, and a client with one block, with no port to choose or task to stop.
- An upload of any size can be read as a stream or echoed as a response's `stream`, in both engines, with memory for two pieces.
- WebSockets from a browser on another site are refused by default.
- A program finds a dead WebSocket by pinging and reading `heard_ms()`, from two tasks.

## Alternatives considered

- **`http.test_server(handler) -> TestServer`** returning a running server, like Go's `httptest.NewServer`: it breaks 9.2.
- **A stream made from a function** (`Stream.from(next)`) for `body_chunks()`: native code would have to call a Kavach function from the runtime's reader. A channel is a stream already, in both engines.
- **`body_chunks()` failing the handler on a bad read (a panic)**: a client that leaves mid-upload would log a panic for each such request.
- **No `Origin` check by default** (Go's gorilla checks; Node's `ws` does not): a page on any site could open a WebSocket with the user's cookies.
- **An event client that retries forever**, as browsers do: a test or a CLI against a dead server would hang with no error to show.
- **A pong timeout setting on the WebSocket**: a second way to say what `heard_ms()` and a loop say.

- 2026-12-10, at landing: `r.body_chunks()` and a response's `Stream<Bytes>` were also built by [decision 0232](0232-streams-the-runtime-makes.md), as a stream the runtime makes from `read_body()`, whose failed reads go to the statement's `try` (2.22). That one was kept, so point 3 is not built: the server doesn't read a body ahead of its handler. Reading ahead is noted for later in the to-do.
- 2026-12-16: point 3's reading ahead is built, under `r.read_body()` and so under `r.body_chunks()` too ([decision 0300](0300-http-bodies-in-pieces.md)).
