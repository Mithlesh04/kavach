# std.net.connect_quic

`net.connect_quic(address, protocols: [String], roots: String = "", cert: String = "", key: String = "") -> Connection ! NetError` opens a QUIC connection, offering `protocols` (ALPN). The server's certificate is checked as `connect_tls` checks it. Streams are opened and read with `open_stream`, `write_stream` and `read_stream`. It needs `Net`. See [spec 14.10](../../../../docs/spec/14-standard-library/10-net.md).

A connection that succeeds needs a QUIC server with a certificate; the spec gives none a case could use, so this item has no positive case yet.

| Case | Category | Check | About |
|---|---|---|---|
| n/a | basic | | needs a QUIC server with a certificate (see above) |
| n/a | forms | | not required for a function |
| n/a | inputs | | needs a connection that succeeds (see above) |
| n/a | nest | | needs a connection that succeeds (see above) |
| n/a | chain | | needs a connection that succeeds (see above) |
| n/a | edges | | needs a connection that succeeds (see above) |
| [fails-denied-outside-its-port](fails-denied-outside-its-port.kav) | fails | failure | `Denied` outside `uses Net(port: 443)` |
| [conformance: net-quic-listeners-prove-who-they-are](../../../conformance/14-standard-library/net-quic-listeners-prove-who-they-are.kav) | fails | failure | `roots` that aren't certificates |
| [conformance: net-quic-mutual-tls-settings-are-checked](../../../conformance/14-standard-library/net-quic-mutual-tls-settings-are-checked.kav) | fails | failure | mutual TLS settings |
| [conformance: net-stream-methods-fail-on-tcp](../../../conformance/14-standard-library/net-stream-methods-fail-on-tcp.kav) | fails | failure | stream methods on a TCP connection |
| [misuse-protocols-left-out](misuse-protocols-left-out.kav) | misuse | negative | no protocols |
| [misuse-pub-fn-without-uses-net](misuse-pub-fn-without-uses-net.kav) | misuse | negative | a `pub fn` without `uses Net` |
| n/a | recipes | | needs a connection that succeeds (see above) |
| [stages-test-needs-net.cases.toml](../stages-test-needs-net.cases.toml), row `std.net.connect_quic` | stages | negative | `main` has every capability; a `test` block without `uses Net` is refused at check |
| [stages-fake-network-refuses.cases.toml](../stages-fake-network-refuses.cases.toml), row `std.net.connect_quic` | stages | positive | under `kavach test` with `Net = fake` it fails, and nothing goes on the network |
