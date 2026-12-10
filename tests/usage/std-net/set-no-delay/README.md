# std.net.Connection.set_no_delay

`conn.set_no_delay(on: Bool)` says whether each `write` goes out at once (`true`, the default for every TCP connection) or a small one may wait to join the next (`false`, Nagle's algorithm). Either way the same bytes arrive in the same order. It does nothing on a QUIC connection or a closed one. See [spec 14.10](../../../../docs/spec/14-standard-library/10-net.md#socket-options).

When a packet goes out is not something a case can print, so the cases check that the bytes are the same.

| Case | Category | Check | About |
|---|---|---|---|
| [basic-small-writes-may-wait](basic-small-writes-may-wait.kav) | basic | positive | small writes joined, every byte read |
| [forms-named-argument](forms-named-argument.kav) | forms | positive | `on:` by name |
| n/a | layout | | made by the tool from the other cases |
| [inputs-a-condition](inputs-a-condition.kav) | inputs | positive | the setting worked out from a condition |
| n/a | types | | it takes a `Bool`; text is a misuse case |
| n/a | nest | | it gives no value |
| n/a | chain | | it gives no value |
| [places-the-server-side](places-the-server-side.kav) | places | positive | on a connection a listener accepted |
| [mix-clients-in-tasks-waited-in-order.cases.toml](../mix-clients-in-tasks-waited-in-order.cases.toml) | mix | positive, 1 row | three clients in tasks, waited for in the order made, with `for`, `while` and `??`: row `std.net.Connection.set_no_delay` |
| [conformance: net-no-delay-changes-how-not-what-a-connection-sends](../../../conformance/14-standard-library/net-no-delay-changes-how-not-what-a-connection-sends.kav) | edges | conformance | off and on again, and a closed connection |
| n/a | fails | | it never fails: on a closed connection it does nothing |
| [misuse-the-setting-as-text](misuse-the-setting-as-text.kav) | misuse | negative | text for the `Bool` |
| [misuse-the-setting-left-out](misuse-the-setting-left-out.kav) | misuse | negative | no argument |
| [recipes-a-chatty-logger](recipes-a-chatty-logger.kav) | recipes | positive | many one-byte writes with the delay on |
| [recipes-letters-in-tiny-writes](recipes-letters-in-tiny-writes.kav) | recipes | positive | tiny writes with the delay on, the last with it off |
| [recipes-a-ping-pong-protocol](recipes-a-ping-pong-protocol.kav) | recipes | positive | three rounds of PING and PONG, each write sent at once |
| n/a | stages | | no stage changes the result |
