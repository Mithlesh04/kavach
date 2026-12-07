# std.net.listen_quic

`net.listen_quic(address, cert, key, protocols: [String] = [], clients: String = "") -> Listener ! NetError` listens for QUIC connections on a UDP port, proving who the server is with `cert` and `key` as `listen_tls` does. `listener.accept()` gives each connection once its handshake is done. It needs `Net`. See [spec 14.10](../../../../docs/spec/14-standard-library/10-net.md).

A listener that works needs a certificate and key; the spec gives none a case could use, so this item has no positive case yet.

| Case | Category | Check | About |
|---|---|---|---|
| n/a | basic | | needs a certificate and key (see above) |
| n/a | forms | | not required for a function |
| n/a | inputs | | needs a certificate and key (see above) |
| n/a | nest | | needs a listener that works (see above) |
| n/a | chain | | needs a listener that works (see above) |
| n/a | edges | | needs a listener that works (see above) |
| [fails-denied-outside-its-port](fails-denied-outside-its-port.kav) | fails | failure | `Denied` outside `uses Net(port: 4433)` |
| [conformance: net-quic-listeners-prove-who-they-are](../../../conformance/14-standard-library/net-quic-listeners-prove-who-they-are.kav) | fails | failure | a certificate and key that aren't PEM |
| [misuse-protocols-as-text](misuse-protocols-as-text.kav) | misuse | negative | one protocol as text, not a list |
| [misuse-pub-fn-without-uses-net](misuse-pub-fn-without-uses-net.kav) | misuse | negative | a `pub fn` without `uses Net` |
| n/a | recipes | | needs a listener that works (see above) |
| [stages-test-needs-net.cases.toml](../stages-test-needs-net.cases.toml), row `std.net.listen_quic` | stages | negative | `main` has every capability; a `test` block without `uses Net` is refused at check |
