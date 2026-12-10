# std.net.set_keepalive

`net.set_keepalive(conn, idle: Duration, interval: Duration, count: Int) ! NetError` turns on TCP keepalive on `conn`: after `idle` with nothing received, the system sends a probe every `interval`, and drops the connection after `count` probes with no answer. Times count in whole seconds, rounded up, from 1 to 32,767; `count` from 1 to 127; other values fail with `Failed` before the system is asked. It fails on a Unix socket, and does nothing on a closed connection. It is a function, not a method. See [spec 14.10](../../../../docs/spec/14-standard-library/10-net.md#socket-options).

A probe is sent only after `idle`, at least a second, so no case waits for one: they check what is accepted and refused, and that the bytes are the same.

| Case | Category | Check | About |
|---|---|---|---|
| [basic-the-same-bytes-arrive](basic-the-same-bytes-arrive.kav) | basic | positive | the server reads what was sent |
| [forms-named-arguments](forms-named-arguments.kav) | forms | positive | `idle:`, `interval:` and `count:` by name |
| n/a | layout | | made by the tool from the other cases |
| [inputs-settings-from-a-record](inputs-settings-from-a-record.kav) | inputs | positive | the settings from a record |
| n/a | types | | it takes a `Connection`, two `Duration`s and an `Int`; a wrong one is a misuse case |
| n/a | nest | | it gives no value |
| n/a | chain | | it gives no value |
| n/a | places | | the same as any call that needs `Net`; the recipe calls it in a helper that opens the connection |
| [mix-settings-records-in-a-loop](mix-settings-records-in-a-loop.kav) | mix | positive | settings records with defaults tried in a `for` loop, those past the limits caught with `continue` |
| [mix-clients-in-tasks-waited-in-order.cases.toml](../mix-clients-in-tasks-waited-in-order.cases.toml) | mix | positive, 1 row | three clients in tasks, waited for in the order made, with `for`, `while` and `??`: row `std.net.set_keepalive` |
| [mix-errors-matched-in-catch-arms.cases.toml](../mix-errors-matched-in-catch-arms.cases.toml) | mix | failure, 1 row | the `NetError` told by a `match` in `catch` arms, one `Failed` arm with a guard on the reason: row `std.net.set_keepalive` |
| [edges-rounded-up-to-seconds.cases.toml](edges-rounded-up-to-seconds.cases.toml) | edges | positive, 4 rows | 1 ms, a time rounded up to 32,767 s, the count 127, an interval as long as idle |
| [conformance: net-keepalive-checks-a-silent-peer](../../../conformance/14-standard-library/net-keepalive-checks-a-silent-peer.kav) | edges | conformance | the limits, an accepted connection, a closed one |
| [fails-past-the-limits.cases.toml](fails-past-the-limits.cases.toml) | fails | failure, 4 rows | a negative time, an interval of 0, a time rounded past 32,767 s, a negative count |
| [fails-on-a-unix-socket](fails-on-a-unix-socket.kav) | fails | failure | `Failed` on a Unix socket |
| [misuse-not-a-method](misuse-not-a-method.kav) | misuse | negative | called as a method of `Connection` |
| [misuse-a-count-as-a-duration](misuse-a-count-as-a-duration.kav) | misuse | negative | a `Duration` for the count |
| [recipes-a-database-connection](recipes-a-database-connection.kav) | recipes | positive | keepalive on a long-lived database connection |
| [recipes-settings-from-json](recipes-settings-from-json.kav) | recipes | positive | settings in seconds from JSON made durations |
| [recipes-fall-back-from-bad-settings](recipes-fall-back-from-bad-settings.kav) | recipes | positive | a count past 127 fails with `Failed`, and the defaults are used |
| n/a | stages | | no stage changes the result: the limits are checked while the program runs |
