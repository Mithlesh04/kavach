# std.net.connect_unix

`net.connect_unix(path) -> Connection ! NetError` connects to the Unix socket at `path`, a file path of at most about 100 bytes. The connection is a `Connection`, as TCP's is. It fails with `Refused` when nobody listens at `path`, and with `Denied` under a `uses Net(host:, port:)`. It needs `Net`. See [spec 14.10](../../../../docs/spec/14-standard-library/10-net.md#unix-sockets).

Every case that runs has `Needs: net, files`: it listens with `net.listen_unix` at a path in the case's own empty folder, and the listener removes its socket file when it closes.

| Case | Category | Check | About |
|---|---|---|---|
| [basic-ask-and-hear-back](basic-ask-and-hear-back.kav) | basic | positive | send a question, read the answer until the close |
| n/a | forms | | one way to call it |
| n/a | layout | | made by the tool from the other cases |
| [inputs.cases.toml](inputs.cases.toml) | inputs | positive, 3 rows | the path as a variable, the listener's address and a template |
| n/a | types | | it takes a `String` and gives a `Connection` |
| [nest-peer-is-the-path](nest-peer-is-the-path.kav) | nest | positive | the connection's `peer()` is the socket's path |
| [chain-read-a-list-into-lines](chain-read-a-list-into-lines.kav) | chain | positive | read, text and lines in one chain |
| n/a | places | | the same as `net.connect`, shown in [connect](../connect/README.md) |
| [mix-a-reply-into-a-record-with-defaults](mix-a-reply-into-a-record-with-defaults.kav) | mix | positive | a JSON reply decoded into a record with defaults; `Refused` matched in a `catch` arm |
| [mix-unix-socket-inside-a-host-limit.cases.toml](../mix-unix-socket-inside-a-host-limit.cases.toml) | mix | failure, 1 row | `Denied` inside `uses Net(host: "127.0.0.1")`, as a Unix socket has no host; outside it works: row `std.net.connect_unix` |
| [edges-after-the-listener-closes](edges-after-the-listener-closes.kav) | edges | positive | the socket file is gone, so `Refused` |
| [fails.cases.toml](fails.cases.toml) | fails | failure, 2 rows | `Refused` with nobody listening, `Failed` for a path past the system's limit |
| [conformance: net-unix-sockets-have-no-host-or-port](../../../conformance/14-standard-library/net-unix-sockets-have-no-host-or-port.kav) | fails | conformance | `Denied` under `uses Net(host:)` and `uses Net(port:)` |
| [misuse-a-port-for-the-path](misuse-a-port-for-the-path.kav) | misuse | negative | a port number where the path goes |
| [misuse-pub-fn-without-uses-net](misuse-pub-fn-without-uses-net.kav) | misuse | negative | a `pub fn` that connects without `uses Net` |
| [recipes-ask-a-local-service](recipes-ask-a-local-service.kav) | recipes | positive | a tool asks a daemon's control socket for its status |
| [recipes-a-json-status-over-a-socket](recipes-a-json-status-over-a-socket.kav) | recipes | positive | a daemon's JSON status read and decoded |
| [recipes-say-when-the-service-is-down](recipes-say-when-the-service-is-down.kav) | recipes | positive | `Refused` read as not running, then running |
| [stages-test-needs-net.cases.toml](../stages-test-needs-net.cases.toml), row `std.net.connect_unix` | stages | negative | `main` has every capability; a `test` block without `uses Net` is refused at check |
