# std.net.Connection.open_stream

`conn.open_stream(two_way: Bool) -> Int ! NetError` opens a QUIC stream, two-way or only for sending, and gives its number; it waits while the other side allows no more. It works on a QUIC connection only; on a TCP one it fails. See [spec 14.10](../../../../docs/spec/14-standard-library/10-net.md).

| Case | Category | Check | About |
|---|---|---|---|
| n/a | basic, inputs, nest, chain, places, mix, edges, recipes | | needs a QUIC connection that succeeds, which needs a server certificate a client trusts; the spec gives no case one (see [connect-quic](../connect-quic/README.md)) |
| [forms-named-arguments](forms-named-arguments.kav) | forms | positive | open_stream takes its arguments by name; on a TCP connection it fails as it does by position. |
| n/a | layout | | made by the tool from the other cases (format.md); no line break changes what the call means |
| n/a | types | | it takes and gives values of fixed types; it has no type parameter |
| [misuse-wrong-type](misuse-wrong-type.kav) | misuse | negative | `two_way` as text |
| [fails-on-a-tcp-connection](fails-on-a-tcp-connection.kav) | fails | positive | open_stream fails on a TCP connection: the stream methods are QUIC's. |
| [conformance: net-stream-methods-fail-on-tcp](../../../conformance/14-standard-library/net-stream-methods-fail-on-tcp.kav) | fails | conformance | every stream method on a TCP connection |
| n/a | stages | | `Net` is checked where the connection is made, in `connect_quic`'s stages; the method adds nothing that differs by stage |
