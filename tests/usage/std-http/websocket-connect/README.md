# std.http.websocket_connect

`http.websocket_connect(url, roots: String = "") -> WebSocket ! HttpError` opens a client WebSocket to a `ws://` or `wss://` URL, taken by the same rules as an HTTP URL, a `wss://` server's certificate checked with `roots`. `ws.receive()` gives `WsMessage.Text(text)`, `WsMessage.Binary(data)` or `none`; `send_text`, `send_bytes` and `close` do as named. It needs `Net` ([spec 14.11](../../../../docs/spec/14-standard-library/11-http/06-websockets.md)).

| Case | Category | Check | About |
|---|---|---|---|
| [basic-send-bytes](basic-send-bytes.kav) | basic | positive | Bytes out and back |
| [edges-text-past-ascii](edges-text-past-ascii.kav) | edges | positive | Text past ASCII and empty text |
| [misuse-without-net](misuse-without-net.kav) | misuse | negative | A `pub fn` without `uses Net` |
| [fails-bad-urls.cases.toml](fails-bad-urls.cases.toml) | fails | failure, 3 rows | URLs refused before connecting |
| [recipes-ask-prices-over-one-socket](recipes-ask-prices-over-one-socket.kav) | recipes | positive | Several questions and answers over one socket |
| [conformance: http-urls-never-add-a-line-to-a-request](../../../conformance/14-standard-library/http-urls-never-add-a-line-to-a-request.kav) | fails | failure | Covered by conformance: a line break in the URL |
| [conformance: http-responses-past-the-fetch-limits-fail](../../../conformance/14-standard-library/http-responses-past-the-fetch-limits-fail.kav) | edges | positive | Covered by conformance: an answer without end |
| n/a | inputs, nest, chain | | It takes only a URL (covered by `std.http.get`'s inputs), and the `WebSocket` it gives is used through its methods, statement by statement |
| [stages-test-needs-uses.cases.toml](../stages-test-needs-uses.cases.toml), row `std.http.websocket_connect` | stages | negative | `main` has every capability; a `test` block without `uses` is refused at check |
