# std.http.websocket_connect

`http.websocket_connect(url, roots: String = "") -> WebSocket ! HttpError` opens a client WebSocket to a `ws://` or `wss://` URL, taken by the same rules as an HTTP URL, a `wss://` server's certificate checked with `roots`. `ws.receive()` gives `WsMessage.Text(text)`, `WsMessage.Binary(data)` or `none`; `send_text`, `send_bytes` and `close` do as named. It needs `Net` ([spec 14.11](../../../../docs/spec/14-standard-library/11-http/06-websockets.md)).

| Case | Category | Check | About |
|---|---|---|---|
| [basic-send-bytes](basic-send-bytes.kav) | basic | positive | Bytes out and back |
| [edges-text-past-ascii](edges-text-past-ascii.kav) | edges | positive | Text past ASCII and empty text |
| [misuse-without-net](misuse-without-net.kav) | misuse | negative | A `pub fn` without `uses Net` |
| [fails-bad-urls.cases.toml](fails-bad-urls.cases.toml) | fails | failure, 3 rows | URLs refused before connecting |
| [fails-lines-in-other-text.cases.toml](../fails-lines-in-other-text.cases.toml), rows `…protocol…` | fails | failure, 6 rows | a subprotocol that isn't a token: `BadMessage`, with nothing sent |
| [recipes-ask-prices-over-one-socket](recipes-ask-prices-over-one-socket.kav) | recipes | positive | Several questions and answers over one socket |
| [recipes-place-an-order-and-read-the-receipt](recipes-place-an-order-and-read-the-receipt.kav) | recipes | positive | Orders sent as JSON, receipts decoded |
| [recipes-send-a-compressed-batch](recipes-send-a-compressed-batch.kav) | recipes | positive | A gzip batch sent as one binary message |
| [conformance: http-urls-never-add-a-line-to-a-request](../../../conformance/14-standard-library/http-urls-never-add-a-line-to-a-request.kav) | fails | failure | Covered by conformance: a line break in the URL |
| [conformance: http-responses-past-the-fetch-limits-fail](../../../conformance/14-standard-library/http-responses-past-the-fetch-limits-fail.kav) | edges | positive | Covered by conformance: an answer without end |
| n/a | inputs, nest, chain | | It takes only a URL (covered by `std.http.get`'s inputs), and the `WebSocket` it gives is used through its methods, statement by statement |
| [stages-test-needs-uses.cases.toml](../stages-test-needs-uses.cases.toml), row `std.http.websocket_connect` | stages | negative | `main` has every capability; a `test` block without `uses` is refused at check |
| n/a | layout | | made by the tool from the other cases (format.md); no line break changes what the call means |
| [forms-network-named-arguments.cases.toml](../forms-network-named-arguments.cases.toml), row `websocket_connect` | forms | positive, 1 row | every argument by name, the options too |
| [forms-network-named-by-use.cases.toml](../forms-network-named-by-use.cases.toml), row `websocket_connect` | forms | positive, 1 row | named alone after `use std.http.{…}` brings it in |
| [places-in-a-helper-with-uses-net.cases.toml](../places-in-a-helper-with-uses-net.cases.toml), row `websocket_connect` | places | positive, 1 row | in a `pub fn` that says `uses Net` and passes its error on |
| [places-in-a-spawned-task.cases.toml](../places-in-a-spawned-task.cases.toml), row `websocket_connect` | places | positive, 1 row | in a task of its own, its result from `wait` |
| [types-the-socket-and-its-messages](types-the-socket-and-its-messages.kav) | types | positive | a `WebSocket`, a `WsMessage?`, its `String` and `Bytes` |
| [mix-each-message-in-a-loop-with-match](mix-each-message-in-a-loop-with-match.kav) | mix | positive | a `for` loop over messages, a `match` choosing how each is sent |
