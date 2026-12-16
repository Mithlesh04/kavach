# 14.11.6 WebSockets and events

WebSockets and server-sent events, served and opened.

**WebSockets and events.** A handler can answer with a response that takes over the connection ([decision 0092](../../../decisions/0092-websockets-and-server-sent-events.md)): the server sends its head, then gives the connection to a function, on the connection's own task, until that function returns.

| Written | Gives |
|---|---|
| `http.websocket(r, session: fn(WebSocket) ! NetError, protocols:, origins:, headers:, compress:) -> Response` | Accepts a WebSocket (RFC 6455): `101 Switching Protocols`, then `session`; 400 for a request that isn't one, 403 for an origin it doesn't allow (*WebSocket control*, below) |
| `http.events(r, feed: fn(EventStream) ! NetError) -> Response` | Server-sent events: `200` with `text/event-stream`, then `feed` |
| `http.websocket_connect(url, roots: String = "", protocols:, headers:, compress:) -> WebSocket ! HttpError` | A client's WebSocket to `ws://` or `wss://` `url`, a `wss://` server's certificate checked with `roots` as `http.request` checks it |
| `ws.receive(wait: Duration = 30.seconds) -> WsMessage? ! NetError` | The next message, `WsMessage.Text(text)` or `WsMessage.Binary(data)`, or `none` once the other end closed (*Deadlines*, below) |
| `ws.send_text(text, wait: Duration = 30.seconds)`, `ws.send_bytes(data, wait:)` | Sends one message |
| `ws.send_pieces(pieces: Stream<Bytes>, text: Bool = false, wait: Duration = 30.seconds) ! NetError` | Sends one message made over time, each piece as it comes (*A message in pieces*, below) |
| `ws.close(code: Int = 1000, reason: String = "")` | Says goodbye and closes the connection; the rest of a WebSocket's control (subprotocols, origins, close codes, pings) is in *WebSocket control*, below |
| `out.send(data, event: "", id: "")` | Sends one event, in the WHATWG format: an `event:` line when `event` isn't empty, an `id:` line when `id` isn't, a `data:` line for each line of `data` (one empty `data:` line for `""`), then an empty line. Lines end in `\n`. A line break in `event` or `id` breaks its contract (*Line breaks in an event*, below) |

Pings are answered without the program seeing them. A message larger than `max_body_bytes` closes the socket with status 1009, text that isn't UTF-8 with 1007, and a frame that breaks RFC 6455 (one from a client that isn't masked, of an unknown kind, or out of order) with 1002; `receive` then fails, its reason saying why. One task may `receive` while other tasks send on the same WebSocket (copies of it share the connection, as a `Connection`'s do): sends take turns, in the order they asked, and each writes its whole message, so two messages never mix on the wire. Receiving is for one task at a time. A WebSocket or an event stream counts as a connection, not as a request in flight. Over HTTP/2 and HTTP/3 neither is offered yet: such a request gets 501.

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

**A session or a feed that panics** ends alone: its connection closes, so the client isn't left waiting, and the server goes on. So does a response's `stream` that panics while it is sent.

**Line breaks in an event.** An event is made of lines, so a line break in its name or its id would let text from outside add lines, and whole events, to the stream. `out.send` requires that `event` and `id` hold no LF and no CR: one that does is a panic, and a compile error when the text is known (7.7). `data` may hold any: a CR LF, an LF and a CR alone each end a line of it, as a browser reads them, and the browser joins the lines with `\n`.

```kavach
try out.send("hi", event: `news\nid: 7`)      // compile error: breaks `require`
try out.send(`one\r\ntwo\rthree`)           // three `data:` lines
```

## WebSocket control

The handshake and the closing take settings, and a WebSocket says how it closed (RFC 6455, [decision 0248](../../../decisions/0248-http-tests-and-live-connections.md)).

| Written | Gives |
|---|---|
| `http.websocket(r, session, protocols: [String] = [], origins: [String] = [], headers: [Header] = [], compress: Bool = false)` | Accepts the WebSocket in `r` (above), choosing a subprotocol from `protocols`, checking its `origin` against `origins`, adding `headers` to the `101`, and compressing messages (*Compressed messages*, below) |
| `http.websocket_connect(url, roots: String = "", protocols: [String] = [], headers: [Header] = [], compress: Bool = false)` | A client's WebSocket, offering `protocols`, and compression, and sending `headers` (an `authorization` or a `cookie`, say) with the handshake |
| `ws.protocol() -> String` | The subprotocol both ends chose; `""` for none |
| `ws.close(code: Int = 1000, reason: String = "")` | Says goodbye with `code` and `reason`, then closes the connection |
| `ws.closed() -> (code: Int, reason: String)?` | Once `receive` gave `none`: the code and reason the other end closed with, code 1005 when it gave none; `none` before, and when the connection was lost without a close |
| `ws.ping(data: Bytes = Bytes([])) ! NetError` | Sends a ping; the other end answers with a pong |
| `ws.heard_ms() -> Int` | When anything last came from the other end (`time.monotonic_ms()`, 14.4): a message, a ping or a pong |

**Subprotocols.** A client offers them in `sec-websocket-protocol`. The server takes the first of its `protocols` that the client offered and names it in its answer; with none in common, or no `protocols`, it names none. The client checks the answer: a subprotocol it didn't offer fails `websocket_connect` with `BadMessage`.

**Origins.** A browser says which page opened a WebSocket in `origin`, and any page can try to open one to any server, with the user's cookies. So a request with an `origin` is accepted only when the origin's host (with its port) is the request's `host`, or the origin is one of `origins`, written as browsers send it (`https://app.example.com`); others get 403. A request without `origin` (not from a browser) is accepted (for a maintainer's review).

**Closing.** `ws.close(code, reason)` sends a close frame with them: `code` from 1000 to 4999, but not 1004 to 1006 or 1015, which are never sent, and `reason` at most 123 bytes of UTF-8; anything else panics, as a broken `require` does. A close that comes is answered with the same code, and `receive` gives `none`.

**Finding a dead peer.** `receive` answers pings and takes pongs without the program seeing them, but each one counts for `heard_ms()`. A program pings now and then from one task while another receives, and closes a WebSocket that has heard nothing for too long:

```kavach
fn keep_alive(ws: WebSocket) ! NetError uses Net, Clock {
    while true {
        time.sleep(10.seconds)
        if time.monotonic_ms() - ws.heard_ms() > 30_000 {
            ws.close(code: 1001, reason: "no answer")
            return
        }
        try ws.ping()
    }
}
```

```kavach
fn chat(r: Request) -> Response {
    const session = (ws: WebSocket) => {
        try ws.send_text(`speaking {ws.protocol()}`)
        ws.close(code: 4000, reason: "done")
    }
    http.websocket(r, session, protocols: ["chat.v2", "chat.v1"], origins: ["https://app.example.com"])
}

const ws = try http.websocket_connect("ws://127.0.0.1:8080/chat", protocols: ["chat.v1"], headers: [Header(name: "authorization", value: "Bearer abc")])
print(ws.protocol())                      // chat.v1
print(try ws.receive())                   // Text(text: "speaking chat.v1")
print(try ws.receive())                   // none
print(ws.closed())                        // (code: 4000, reason: "done")
```

## Deadlines

`ws.receive(wait:)` fails with `TimedOut` when nothing at all comes from the other end for `wait`, 30 seconds unless the call says otherwise: not a message, not a part of one, not a ping or a pong. The WebSocket goes on as it was: what had come of a message is kept, and the next `receive` gives the message once the rest is here. So one task can find a dead peer by itself, with a ping when it is quiet:

```kavach
fn listen(ws: WebSocket) ! NetError uses Net {
    let pinged = false
    while true {
        const got = ws.receive(wait: 20.seconds) catch e => match e {
            NetError.TimedOut(_) if not pinged => {
                try ws.ping()           // quiet: a live peer answers
                pinged = true
                continue
            }
            _ => return ws.close(code: 1001, reason: "no answer"),
        }
        pinged = false
        handle(got ?? return)
    }
}
```

`ws.receive().timeout(d)` (9.6) is another thing: it cancels the task that reads, and with it what that task had read of a message. Use `wait`.

A send has `wait` to go out, 30 seconds unless it says otherwise, each piece of `send_pieces` its own; waiting for its turn doesn't count. A peer that doesn't read fills the connection, and then the send fails with `TimedOut`. Part of a frame may be out by then, and nothing sent after it could be understood, so the connection is closed. So it is when a task is cancelled while it sends.

## A message in pieces

`ws.send_pieces(pieces)` sends one message whose data is made or read over time: a file, an export, a model's answer as it comes. Each piece goes out at once, in a frame of its own (RFC 6455 5.4), and the other end's `receive` gives the message once it is whole. With `text: true` the message is text, and the pieces joined must be UTF-8; a character may be cut between two of them. No pieces are an empty message.

```kavach
fn export(ws: WebSocket) ! Error uses Net, Fs.read {
    try ws.send_pieces(try fs.chunks("orders.csv", 65_536), text: true)
}
```

Messages take turns: another task's `send_text` waits until the last piece is out. Pings, pongs and `close` go out between two pieces.

## Compressed messages

With `compress: true`, `http.websocket` takes a client's offer of `permessage-deflate` (RFC 7692), which browsers make, and `http.websocket_connect` offers it; messages are then compressed both ways, when both ends agree, and go as they are otherwise ([decision 0303](../../../decisions/0303-websocket-compression-message-by-message.md)). It is off by default: it costs time for each message, and a secret sent in one message with text an attacker chose can be guessed from its size.

```kavach
fn feed(r: Request) -> Response {
    http.websocket(r, ws => try ws.send_text(json.stringify(prices(), 0)), compress: true)
}

const ws = try http.websocket_connect("wss://api.example.com/feed", compress: true)
```

Each message is compressed on its own: the two ends agree to keep nothing from one message to the next (`server_no_context_takeover`, `client_no_context_takeover`), so a WebSocket that says nothing holds no memory for it. A message under 128 bytes, or one that wouldn't come out smaller, is sent as it is. An offer that asks this server to keep a smaller window (`server_max_window_bits`) is passed over, and a server that answers with something not offered fails `websocket_connect` with `BadMessage`.

A message received is held to the same limit after it is decompressed as before: one that would grow past `max_body_bytes` is stopped there and closes the socket with 1009, so a small message that expands without end (a "zip bomb") never fills memory. One that can't be decompressed closes it with 1007.
