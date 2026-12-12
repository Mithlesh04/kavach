# std.net.Connection.accept_stream

`conn.accept_stream() -> Int? ! NetError` waits for the next two-way QUIC stream the other side opens and gives its number, or `none` once the connection has ended. It has no deadline unless `.timeout(d)` sets one. It fails on a TCP connection. See [spec 14.10](../../../../docs/spec/14-standard-library/10-net.md).

A QUIC connection needs a server with a certificate the client trusts; the spec gives none a case could use, so this item has no positive case yet.

| Case | Category | Check | About |
|---|---|---|---|
| n/a | basic | | needs a QUIC connection (see above) |
| n/a | forms | | needs a QUIC connection (see above) |
| n/a | layout | | made by the tool from the other cases |
| n/a | inputs | | it takes no arguments |
| n/a | types | | it gives `Int?`, shown in the misuse case |
| n/a | nest | | needs a QUIC connection (see above) |
| n/a | chain | | needs a QUIC connection (see above) |
| n/a | places | | needs a QUIC connection (see above) |
| n/a | mix | | needs a QUIC connection (see above) |
| n/a | edges | | needs a QUIC connection (see above) |
| [fails-on-a-tcp-connection](fails-on-a-tcp-connection.kav) | fails | failure | called on a TCP connection |
| [conformance: net-stream-methods-fail-on-tcp](../../../conformance/14-standard-library/net-stream-methods-fail-on-tcp.kav) | fails | conformance | the other stream methods on TCP |
| [misuse-an-optional-as-a-number](misuse-an-optional-as-a-number.kav) | misuse | negative | the `Int?` used as an `Int` |
| [misuse-without-try](misuse-without-try.kav) | misuse | negative | the error left unhandled |
| n/a | recipes | | needs a QUIC connection (see above) |
| [stages-fake-network-refuses.cases.toml](../stages-fake-network-refuses.cases.toml), rows `std.net.connect_quic` and `std.net.listen_quic` | stages | positive | no QUIC connection can be made on the fake network of `kavach test`, so no stream is waited for |
