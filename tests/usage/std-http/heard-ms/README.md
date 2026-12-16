# std.http.WebSocket.heard_ms

`ws.heard_ms() -> Int` says when anything last came from the other end of a WebSocket: a message, a ping or a pong, in the milliseconds of `time.monotonic_ms()` (14.4). With `ws.ping()`, a program finds a peer that is gone ([spec 14.11.6](../../../../docs/spec/14-standard-library/11-http/06-websockets.md)). Its values are the clock's, so the cases compare them and never print one.

| Case | Category | Check | About |
|---|---|---|---|
| [basic-after-a-message](basic-after-a-message.kav) | basic | positive | Between the clock before connecting and the clock after the message |
| [types-helpers-network.cases.toml](../types-helpers-network.cases.toml), row `WebSocket.heard_ms` | types | positive, 1 row | what goes in and what comes out, held in variables with their types written |
| [nest-helpers-network.cases.toml](../nest-helpers-network.cases.toml), row `WebSocket.heard_ms` | nest | positive, 1 row | inside another call or expression |
| [chain-helpers-network.cases.toml](../chain-helpers-network.cases.toml), row `WebSocket.heard_ms` | chain | positive, 1 row | its result feeds the next call |
| [places-helpers-network-in-a-test-block.cases.toml](../places-helpers-network-in-a-test-block.cases.toml), row `WebSocket.heard_ms` | places | positive, 1 row | in a `test` block with `uses Net`, against a server of the same test |
| [places-helpers-in-a-spawned-task.cases.toml](../places-helpers-in-a-spawned-task.cases.toml), row `WebSocket.heard_ms` | places | positive, 1 row | in a task of its own, its result from `wait` |
| [mix-helpers-network.cases.toml](../mix-helpers-network.cases.toml), row `times-in-a-list` | mix | positive, 1 row | with loops, `match`, tasks and `Shared`, as each row says |
| [edges-moves-only-when-something-comes](edges-moves-only-when-something-comes.kav) | edges | positive | The same after a wait and a send, later after the answer |
| [misuse-helpers.cases.toml](../misuse-helpers.cases.toml), row `WebSocket.heard_ms` | misuse | negative, 1 row | refused when compiling |
| [recipes-give-up-on-a-silent-peer](recipes-give-up-on-a-silent-peer.kav) | recipes | positive | Pings sent, then a close once nothing came for too long |
| n/a | inputs | | it takes nothing |
| n/a | forms | | a method with no argument: one way to write it |
| n/a | fails | | it reads a number kept by the WebSocket: it can't fail |
| n/a | stages | | it is a method of a WebSocket, and making one needs `Net` already: the rows of `websocket_connect` in [stages-test-needs-uses.cases.toml](../stages-test-needs-uses.cases.toml) |
| n/a | layout | | made by the tool from the other cases |
| [conformance: http-websocket-pings-are-heard](../../../conformance/14-standard-library/http-websocket-pings-are-heard.kav) | edges | conformance | a pong counts, which the program never sees |
