# std.net.Connection.peer_user

`conn.peer_user() -> Int?` gives, on Linux, the user id of the program on the other side of a Unix socket, as the system recorded it when they connected: the system's word, which the other program can't change. It is `none` on macOS and Windows for now, and on TCP. See [spec 14.10](../../../../docs/spec/14-standard-library/10-net.md#unix-sockets).

A user id depends on the machine, so no case prints one: the Linux cases check only that there is one.

| Case | Category | Check | About |
|---|---|---|---|
| [basic-a-unix-client-has-a-user](basic-a-unix-client-has-a-user.kav) | basic | positive | Linux: the server sees a user id |
| n/a | forms | | one way to call it |
| n/a | layout | | made by the tool from the other cases |
| n/a | inputs | | it takes no arguments |
| n/a | types | | it gives an `Int?`, shown in the misuse case |
| [nest-a-default-for-tcp](nest-a-default-for-tcp.kav) | nest | positive | `?? -1` inside a template, on TCP |
| n/a | chain | | an `Int?` is unwrapped first, shown in the nest case |
| [places-the-client-side](places-the-client-side.kav) | places | positive | Linux: the client sees the server's user |
| [mix-clients-in-tasks-waited-in-order.cases.toml](../mix-clients-in-tasks-waited-in-order.cases.toml) | mix | positive, 1 row | three clients in tasks, waited for in the order made, with `for`, `while` and `??`: row `std.net.Connection.peer_user` |
| [edges-none-on-macos-and-windows](edges-none-on-macos-and-windows.kav) | edges | positive | `none` on a Unix socket on macOS and Windows |
| [conformance: net-unix-sockets-have-no-host-or-port](../../../conformance/14-standard-library/net-unix-sockets-have-no-host-or-port.kav) | edges | conformance | `none` on TCP |
| n/a | fails | | it never fails: it gives `none` instead |
| [misuse-an-optional-as-an-int](misuse-an-optional-as-an-int.kav) | misuse | negative | the `Int?` used as an `Int` |
| [recipes-password-only-for-tcp](recipes-password-only-for-tcp.kav) | recipes | positive | trust the system on a Unix socket, ask TCP clients for a password |
| [recipes-trust-a-local-admin](recipes-trust-a-local-admin.kav) | recipes | positive | a stop command let through for a known local user; `Only: linux` |
| [recipes-a-connection-record-for-the-log](recipes-a-connection-record-for-the-log.kav) | recipes | positive | a log record whose user is `none` on TCP |
| n/a | stages | | no stage changes the result: the system records the user when the connection is made |
