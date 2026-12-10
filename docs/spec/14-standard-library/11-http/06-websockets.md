# 14.11.6 WebSockets and events

WebSockets and server-sent events, served and opened.

**WebSockets and events.** A handler can answer with a response that takes over the connection ([decision 0092](../../../decisions/0092-websockets-and-server-sent-events.md)): the server sends its head, then gives the connection to a function, on the connection's own task, until that function returns.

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
