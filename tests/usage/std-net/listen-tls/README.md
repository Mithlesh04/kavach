# std.net.listen_tls

`net.listen_tls(address, cert, key, protocols: [String] = [], clients: String = "") -> Listener ! NetError` listens for TLS connections, proving who the server is with the PEM certificate chain `cert` and private key `key`. `key` takes a secret. It needs `Net`. See [spec 14.10](../../../../docs/spec/14-standard-library/10-net.md).

A listener that works needs a certificate and key; the spec gives none a case could use, so this item has no positive case yet.

| Case | Category | Check | About |
|---|---|---|---|
| n/a | basic | | needs a certificate and key: none is given (see above) |
| n/a | forms | | not required for a function |
| n/a | inputs | | needs a certificate and key (see above) |
| n/a | nest | | needs a listener that works (see above) |
| n/a | chain | | needs a listener that works (see above) |
| n/a | edges | | needs a listener that works (see above) |
| [fails-denied-outside-its-port](fails-denied-outside-its-port.kav) | fails | failure | `Denied` outside `uses Net(port: 8443)` |
| [misuse-key-left-out](misuse-key-left-out.kav) | misuse | negative | the private key left out |
| [misuse-pub-fn-without-uses-net](misuse-pub-fn-without-uses-net.kav) | misuse | negative | a `pub fn` without `uses Net` |
| n/a | recipes | | needs a listener that works (see above) |
| [stages-secret-as-the-certificate](stages-secret-as-the-certificate.kav) | stages | negative | kavach check refuses a secret passed as the certificate, which isn't a secret parameter, before the program runs or reads the environment; as the key it is accepted. |
| [stages-test-needs-net.cases.toml](../stages-test-needs-net.cases.toml), row `std.net.listen_tls` | stages | negative | `main` has every capability; a `test` block without `uses Net` is refused at check |
