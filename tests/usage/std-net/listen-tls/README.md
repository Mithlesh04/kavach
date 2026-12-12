# std.net.listen_tls

`net.listen_tls(address, cert, key, protocols: [String] = [], clients: String = "") -> Listener ! NetError` listens for TLS connections, proving who the server is with the PEM certificate chain `cert` and private key `key`. `key` takes a secret. It needs `Net`. See [spec 14.10](../../../../docs/spec/14-standard-library/10-net.md).

A listener that works needs a certificate and key; the spec gives none a case could use, so this item has no positive case yet.

| Case | Category | Check | About |
|---|---|---|---|
| n/a | basic | | needs a certificate and key: none is given (see above) |
| n/a | forms | | not required for a function |
| n/a | layout | | made by the tool from the other cases (format.md); no line break changes what the call means |
| n/a | inputs | | needs a certificate and key (see above) |
| [types-secure.cases.toml](../types-secure.cases.toml) | types | failure, 1 row | certificate and key as `String` values that aren't PEM, the `NetError`: row `listen-tls-cert-and-key` |
| n/a | nest | | needs a listener that works (see above) |
| n/a | chain | | needs a listener that works (see above) |
| [places-secure.matrix.toml](../places-secure.matrix.toml) | places | failure, 5 combinations | fails without PEM in a function with `uses Net`, a spawned task, a lambda, a `match` arm and a `for` loop: combinations `func=listen_tls` |
| [mix-certificate-from-files.cases.toml](../mix-certificate-from-files.cases.toml) | mix | failure, 1 row | certificate and key read with `fs.read_text` from files that hold no PEM: row `std.net.listen_tls` |
| [mix-errors-matched-in-catch-arms.cases.toml](../mix-errors-matched-in-catch-arms.cases.toml) | mix | failure, 1 row | the `NetError` told by a `match` in `catch` arms, one `Failed` arm with a guard on the reason: row `std.net.listen_tls` |
| n/a | edges | | needs a listener that works (see above) |
| [fails-denied-outside-its-port](fails-denied-outside-its-port.kav) | fails | failure | `Denied` outside `uses Net(port: 8443)` |
| [misuse-key-left-out](misuse-key-left-out.kav) | misuse | negative | the private key left out |
| [misuse-pub-fn-without-uses-net](misuse-pub-fn-without-uses-net.kav) | misuse | negative | a `pub fn` without `uses Net` |
| n/a | recipes | | needs a listener that works (see above) |
| [stages-secret-as-the-certificate](stages-secret-as-the-certificate.kav) | stages | negative | kavach check refuses a secret passed as the certificate, which isn't a secret parameter, before the program runs or reads the environment; as the key it is accepted. |
| [stages-test-needs-net.cases.toml](../stages-test-needs-net.cases.toml), row `std.net.listen_tls` | stages | negative | `main` has every capability; a `test` block without `uses Net` is refused at check |
