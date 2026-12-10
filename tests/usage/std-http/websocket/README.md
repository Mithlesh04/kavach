# std.http.websocket

`http.websocket(r, session: fn(WebSocket) ! NetError) -> Response` accepts a WebSocket (RFC 6455): the server answers `101 Switching Protocols`, then runs `session` on the connection's own task until it returns. A request that isn't a WebSocket request gets 400 ([spec 14.11](../../../../docs/spec/14-standard-library/11-http/06-websockets.md)).

| Case | Category | Check | About |
|---|---|---|---|
| [basic-shout-back](basic-shout-back.kav) | basic | positive | A session answers a text message |
| [edges-session-that-closes-at-once](edges-session-that-closes-at-once.kav) | edges | positive | The client then receives `none` |
| [misuse-session-of-the-wrong-type](misuse-session-of-the-wrong-type.kav) | misuse | negative | Text where the session function goes |
| [recipes-number-each-reply](recipes-number-each-reply.kav) | recipes | positive | A session numbers its replies |
| [recipes-a-calculator-over-json-messages](recipes-a-calculator-over-json-messages.kav) | recipes | positive | JSON commands answered with JSON results |
| [recipes-check-binary-uploads-by-digest](recipes-check-binary-uploads-by-digest.kav) | recipes | positive | Each binary message answered with its SHA-256 |
| [conformance: http-websockets-and-events](../../../conformance/14-standard-library/http-websockets-and-events.kav) | inputs | positive | Covered by conformance: text and binary messages |
| [conformance: http-websocket-refuses-plain-requests](../../../conformance/14-standard-library/http-websocket-refuses-plain-requests.kav) | fails | failure | Covered by conformance: 400 for a plain request |
| [conformance: http-websocket-messages-past-the-limit-close](../../../conformance/14-standard-library/http-websocket-messages-past-the-limit-close.kav) | edges | positive | Covered by conformance: a message past `max_body_bytes` |
| n/a | nest, chain | | The `Response` it gives is only returned from a handler; nothing reads it or chains on it |
| n/a | stages | | it works on a connection or request already open, which only code with `Net` has; the stage rules are those of the call that opened it |
| n/a | layout | | made by the tool from the other cases (format.md); no line break changes what the call means |
| [forms-network-named-arguments.cases.toml](../forms-network-named-arguments.cases.toml), row `websocket` | forms | positive, 1 row | every argument by name, the options too |
| [forms-network-named-by-use.cases.toml](../forms-network-named-by-use.cases.toml), row `websocket` | forms | positive, 1 row | named alone after `use std.http.{…}` brings it in |
| [places-in-a-handler-match-arm.cases.toml](../places-in-a-handler-match-arm.cases.toml), row `websocket` | places | positive, 1 row | in a `match` arm of a handler |
| [types-a-named-session-function](types-a-named-session-function.kav) | types | positive | the session kept in a constant of type `fn(WebSocket) ! NetError` |
| [mix-a-shared-count-across-sessions](mix-a-shared-count-across-sessions.kav) | mix | positive | sessions count visitors in a `Shared` value; clients in a `for` loop |
