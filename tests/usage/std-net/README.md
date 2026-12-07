# std-net

Usage cases for `std.net`: TCP connections, UDP datagrams, TLS and QUIC ([spec 14.10](../../../docs/spec/14-standard-library/10-net.md)), and `net.free_port` and `net.is_free` ([spec 14.25](../../../docs/spec/14-standard-library/25-system.md#programs-ports-and-users)). How a case is written: [format.md](../format.md).

Every case that runs has `Needs: net`. It reaches only a listener or socket the same program opens at `127.0.0.1:0`, and prints no address, port or time: only what the spec fixes. TLS and QUIC need a certificate a client trusts, which the spec gives no case, so those items have failure and misuse cases only.

| Item | Folder | Cases | Missing |
|---|---|---|---|
| `std.net.listen` | [listen/](listen/README.md) | 13 (8 positive, 3 failure, 2 negative) | - |
| `std.net.connect` | [connect/](connect/README.md) | 13 (10 positive, 1 failure, 2 negative) | - |
| `std.net.connect_tls` | [connect-tls/](connect-tls/README.md) | 7 (1 positive, 4 failure, 2 negative) | basic, nest, chain, edges, recipes: no certificate |
| `std.net.listen_tls` | [listen-tls/](listen-tls/README.md) | 4 (1 failure, 3 negative) | basic, inputs, nest, chain, edges, recipes: no certificate |
| `std.net.bind` | [bind/](bind/README.md) | 12 (8 positive, 2 failure, 2 negative) | - |
| `std.net.connect_quic` | [connect-quic/](connect-quic/README.md) | 3 (1 failure, 2 negative) | basic, inputs, nest, chain, edges, recipes: no certificate |
| `std.net.listen_quic` | [listen-quic/](listen-quic/README.md) | 3 (1 failure, 2 negative) | basic, inputs, nest, chain, edges, recipes: no certificate |
| `std.net.free_port` | [free-port/](free-port/README.md) | 6 (4 positive, 2 negative) | - |
| `std.net.is_free` | [is-free/](is-free/README.md) | 9 (7 positive, 2 negative) | - |
| `stages`: every item | [stages-test-needs-net.cases.toml](stages-test-needs-net.cases.toml) | 9 (9 negative) | - |
| `stages`: `listen`, `bind`, `connect_quic` | [stages-fake-network-refuses.cases.toml](stages-fake-network-refuses.cases.toml) | 3 (3 positive) | `free_port`, `is_free`, `listen_tls`, `listen_quic` under the fake network (needs-spec) |

Counts are this group's own files and table rows; the cases the conformance suite already has are linked from each item's README.

## Open questions

- 11.5, 11.8: what `net.free_port`, `net.is_free`, `net.listen_tls` and `net.listen_quic` do under `with Net = fake`. The spec says `listen`, `bind` and `connect_quic` fail. Proposed: every listen fails as `listen` does, `free_port` fails with `Failed`, and `is_free` gives `false`, so no code believes it holds a port.
