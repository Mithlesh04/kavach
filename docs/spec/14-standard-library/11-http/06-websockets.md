# 14.11.6 WebSockets and events

WebSockets and server-sent events, served and opened.

**WebSockets and events.** A handler can answer with a response that takes over the connection ([decision 0092](../../../decisions/0092-websockets-and-server-sent-events.md)): the server sends its head, then gives the connection to a function, on the connection's own task, until that function returns.

| Written | Gives |
|---|---|
| `http.websocket(r, session: fn(WebSocket) ! NetError, protocols:, origins:, headers:) -> Response` | Accepts a WebSocket (RFC 6455): `101 Switching Protocols`, then `session`; 400 for a request that isn't one, 403 for an origin it doesn't allow (*WebSocket control*, below) |
| `http.events(r, feed: fn(EventStream) ! NetError) -> Response` | Server-sent events: `200` with `text/event-stream`, then `feed` |
| `http.websocket_connect(url, roots: String = "", protocols:, headers:) -> WebSocket ! HttpError` | A client's WebSocket to `ws://` or `wss://` `url`, a `wss://` server's certificate checked with `roots` as `http.request` checks it |
| `ws.receive() -> WsMessage? ! NetError` | The next message, `WsMessage.Text(text)` or `WsMessage.Binary(data)`, or `none` once the other end closed |
| `ws.send_text(text)`, `ws.send_bytes(data)` | Sends one message |
| `ws.close(code: Int = 1000, reason: String = "")` | Says goodbye and closes the connection; the rest of a WebSocket's control (subprotocols, origins, close codes, pings) is in *WebSocket control*, below |
| `out.send(data, event: "", id: "")` | Sends one event, in the WHATWG format: an `event:` line when `event` isn't empty, an `id:` line when `id` isn't, a `data:` line for each line of `data` (one empty `data:` line for `""`), then an empty line. Lines end in `\n`. A line break in `event` or `id` breaks its contract (*Line breaks in an event*, below) |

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

**Line breaks in an event.** An event is made of lines, so a line break in its name or its id would let text from outside add lines, and whole events, to the stream. `out.send` requires that `event` and `id` hold no LF and no CR: one that does is a panic, and a compile error when the text is known (7.7). `data` may hold any: a CR LF, an LF and a CR alone each end a line of it, as a browser reads them, and the browser joins the lines with `\n`.

```kavach
try out.send("hi", event: `news\nid: 7`)      // compile error: breaks `require`
try out.send(`one\r\ntwo\rthree`)           // three `data:` lines
```

## WebSocket control

The handshake and the closing take settings, and a WebSocket says how it closed (RFC 6455, [decision 0248](../../../decisions/0248-http-tests-and-live-connections.md)).

| Written | Gives |
|---|---|
| `http.websocket(r, session, protocols: [String] = [], origins: [String] = [], headers: [Header] = [])` | Accepts the WebSocket in `r` (above), choosing a subprotocol from `protocols`, checking its `origin` against `origins`, and adding `headers` to the `101` |
| `http.websocket_connect(url, roots: String = "", protocols: [String] = [], headers: [Header] = [])` | A client's WebSocket, offering `protocols` and sending `headers` (an `authorization` or a `cookie`, say) with the handshake |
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
