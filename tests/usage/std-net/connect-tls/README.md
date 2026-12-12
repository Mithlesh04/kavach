# std.net.connect_tls

`net.connect_tls(address, protocols: [String] = [], roots: String = "", cert: String = "", key: String = "") -> Connection ! NetError` opens a TCP connection encrypted with TLS. The server's certificate is always checked; there is no way to skip it. It needs `Net`. See [spec 14.10](../../../../docs/spec/14-standard-library/10-net.md).

A connection that succeeds needs a server with a certificate a client trusts. The cases may reach only a server the same program starts, and the spec gives no certificate to start one with, so this item has no positive case yet.

| Case | Category | Check | About |
|---|---|---|---|
| n/a | basic | | needs a trusted certificate for a local server: none is given (see above) |
| n/a | forms | | not required for a function |
| n/a | layout | | made by the tool from the other cases (format.md); no line break changes what the call means |
| [inputs.cases.toml](inputs.cases.toml) | inputs | failure, 3 rows | each way of passing the settings, against a server without TLS |
| [types-secure.cases.toml](../types-secure.cases.toml) | types | failure, 2 rows | protocols as `[String]`, roots as `String`, the `NetError` and its `Denied` field: rows `connect-tls-protocols`, `connect-tls-roots` |
| n/a | nest | | needs a connection that succeeds (see above) |
| n/a | chain | | needs a connection that succeeds (see above) |
| [places-secure.matrix.toml](../places-secure.matrix.toml) | places | failure, 5 combinations | `Denied` in a function with `uses Net(port: 443)`, a spawned task, a lambda, a `match` arm and a `for` loop: combinations `func=connect_tls` |
| [mix-with-a-deadline.cases.toml](../mix-with-a-deadline.cases.toml) | mix | failure, 1 row | with `.timeout(d)` inside `uses Net(port: 443)`: `Denied` at once: row `std.net.connect_tls` |
| [mix-errors-matched-in-catch-arms.cases.toml](../mix-errors-matched-in-catch-arms.cases.toml) | mix | failure, 1 row | the `NetError` told by a `match` in `catch` arms, one `Failed` arm with a guard on the reason: row `std.net.connect_tls` |
| n/a | edges | | `roots: "system"` reads the machine's store, which a case may not rely on |
| [conformance: net-tls-to-a-plain-server-fails](../../../conformance/14-standard-library/net-tls-to-a-plain-server-fails.kav) | fails | failure | a server that answers in plain text |
| [fails-denied-outside-its-port](fails-denied-outside-its-port.kav) | fails | failure | `Denied` outside `uses Net(port: 443)` |
| [conformance: tls-has-no-insecure-switch](../../../conformance/14-standard-library/tls-has-no-insecure-switch.kav) | misuse | negative | no argument skips the check |
| [misuse-protocols-as-text](misuse-protocols-as-text.kav) | misuse | negative | one protocol as text, not a list |
| [misuse-pub-fn-without-uses-net](misuse-pub-fn-without-uses-net.kav) | misuse | negative | a `pub fn` without `uses Net` |
| n/a | recipes | | needs a connection that succeeds (see above) |
| [stages-secret-key-passes-check](stages-secret-key-passes-check.kav) | stages | positive | A client key read with env is a secret, and connect_tls's key takes one, so kavach check accepts it with no reveal; it is checked only, as running needs a real server. |
| [stages-test-needs-net.cases.toml](../stages-test-needs-net.cases.toml), row `std.net.connect_tls` | stages | negative | `main` has every capability; a `test` block without `uses Net` is refused at check |
