# std.net.listen_unix

`net.listen_unix(path) -> Listener ! NetError` listens at `path`, making the socket file there; `accept` gives each connection. Its `address()` is the path. It fails with `Failed` when a file is already at `path` or the path is too long, and with `Denied` under a `uses Net(host:, port:)`. Closing the listener, or its last holder letting it go, removes the socket file. It needs `Net`. See [spec 14.10](../../../../docs/spec/14-standard-library/10-net.md#unix-sockets).

Every case that runs has `Needs: net, files` and works in the case's own empty folder.

| Case | Category | Check | About |
|---|---|---|---|
| [basic-accept-and-read](basic-accept-and-read.kav) | basic | positive | accept one client and read what it sent |
| n/a | forms | | one way to call it |
| n/a | layout | | made by the tool from the other cases |
| n/a | inputs | | the path is taken as `connect_unix` takes it, shown in [connect-unix](../connect-unix/README.md) |
| n/a | types | | it takes a `String` and gives a `Listener` |
| [nest-address-is-the-path](nest-address-is-the-path.kav) | nest | positive | the listener's `address()` is its path |
| n/a | chain | | a `Listener` is used through `accept`, shown in the other cases |
| n/a | places | | the same as `net.listen`, shown in [listen](../listen/README.md) |
| [mix-unix-socket-inside-a-host-limit.cases.toml](../mix-unix-socket-inside-a-host-limit.cases.toml) | mix | failure, 1 row | `Denied` inside `uses Net(host: "127.0.0.1")`, as a Unix socket has no host; outside it works: row `std.net.listen_unix` |
| [edges-the-socket-file-comes-and-goes](edges-the-socket-file-comes-and-goes.kav) | edges | positive | the file is there while it listens, gone after `close` |
| [edges-gone-when-its-function-ends](edges-gone-when-its-function-ends.kav) | edges | positive | the file is removed when the last holder lets the listener go |
| [fails-a-file-is-already-there.cases.toml](fails-a-file-is-already-there.cases.toml) | fails | failure, 2 rows | a plain file or another listener at the path |
| [fails-too-long-or-denied.cases.toml](fails-too-long-or-denied.cases.toml) | fails | failure, 2 rows | a path past the system's limit; `Denied` under `uses Net(port:)` |
| [conformance: net-unix-sockets-have-no-host-or-port](../../../conformance/14-standard-library/net-unix-sockets-have-no-host-or-port.kav) | fails | conformance | `Denied` under `uses Net(host:)` |
| [misuse-reuse-port-is-for-tcp](misuse-reuse-port-is-for-tcp.kav) | misuse | negative | `reuse_port:` given to `listen_unix` |
| [misuse-pub-fn-without-uses-net](misuse-pub-fn-without-uses-net.kav) | misuse | negative | a `pub fn` that listens without `uses Net` |
| [recipes-an-admin-socket](recipes-an-admin-socket.kav) | recipes | positive | commands answered on an admin socket until `stop` |
| [recipes-a-local-job-queue](recipes-a-local-job-queue.kav) | recipes | positive | one job taken from each of three connections |
| [recipes-remove-a-stale-socket-file](recipes-remove-a-stale-socket-file.kav) | recipes | positive | a stale file removed, then listening again |
| [stages-test-needs-net.cases.toml](../stages-test-needs-net.cases.toml), row `std.net.listen_unix` | stages | negative | `main` has every capability; a `test` block without `uses Net` is refused at check |
