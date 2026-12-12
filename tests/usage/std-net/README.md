# std-net

Usage cases for `std.net`: TCP connections, UDP datagrams, TLS and QUIC, socket options, IP addresses and Unix sockets ([spec 14.10](../../../docs/spec/14-standard-library/10-net.md)), datagrams in batches, and `net.free_port` and `net.is_free` ([spec 14.25](../../../docs/spec/14-standard-library/25-system.md#programs-ports-and-users)). How a case is written: [format.md](../format.md).

Every case that runs has `Needs: net`. It reaches only a listener or socket the same program opens at `127.0.0.1:0`, or a Unix socket it opens in its own empty folder (`Needs: net, files`), and prints no address, port or time: only what the spec fixes. TLS and QUIC need a certificate a client trusts, which the spec gives no case, so those items have failure and misuse cases only, and the TLS details of a connection are checked where they are `none`. `parse_ip` and `parse_cidr` need no network. No case listens on a port `net.free_port` gives, nor counts on a datagram coming: another program may take the port first (14.25), and a datagram may be lost (14.10).

| Item | Folder | Cases | Missing |
|---|---|---|---|
| `std.net.listen` | [listen/](listen/README.md) | 14 (9 positive, 3 failure, 2 negative) | - |
| `std.net.connect` | [connect/](connect/README.md) | 14 (11 positive, 1 failure, 2 negative) | - |
| `std.net.connect_tls` | [connect-tls/](connect-tls/README.md) | 7 (1 positive, 4 failure, 2 negative) | basic, nest, chain, edges, recipes: no certificate |
| `std.net.listen_tls` | [listen-tls/](listen-tls/README.md) | 4 (1 failure, 3 negative) | basic, inputs, nest, chain, edges, recipes: no certificate |
| `std.net.bind` | [bind/](bind/README.md) | 13 (9 positive, 2 failure, 2 negative) | - |
| `std.net.connect_quic` | [connect-quic/](connect-quic/README.md) | 3 (1 failure, 2 negative) | basic, inputs, nest, chain, edges, recipes: no certificate |
| `std.net.listen_quic` | [listen-quic/](listen-quic/README.md) | 3 (1 failure, 2 negative) | basic, inputs, nest, chain, edges, recipes: no certificate |
| `std.net.Connection.open_stream` | [open-stream/](open-stream/README.md) | 3 (2 positive, 1 negative) | basic, inputs, nest, chain, places, mix, edges, recipes: no certificate |
| `std.net.Connection.write_stream` | [write-stream/](write-stream/README.md) | 3 (2 positive, 1 negative) | basic, inputs, nest, chain, places, mix, edges, recipes: no certificate |
| `std.net.Connection.read_stream` | [read-stream/](read-stream/README.md) | 3 (2 positive, 1 negative) | basic, inputs, nest, chain, places, mix, edges, recipes: no certificate |
| `std.net.free_port` | [free-port/](free-port/README.md) | 6 (4 positive, 2 negative) | - |
| `std.net.is_free` | [is-free/](is-free/README.md) | 8 (6 positive, 2 negative) | - |
| `std.net.Connection.start_tls` | [start-tls/](start-tls/README.md) | 5 (1 positive, 2 failure, 2 negative) | basic, inputs, nest, chain, edges, recipes: no certificate |
| `std.net.Connection.accept_tls` | [accept-tls/](accept-tls/README.md) | 4 (1 failure, 3 negative) | basic, inputs, nest, chain, edges, recipes: no certificate |
| `std.net.Connection.peer_certificate` | [peer-certificate/](peer-certificate/README.md) | 5 (4 positive, 1 negative) | chain, edges: no certificate |
| `std.net.Connection.client_cert` | [client-cert/](client-cert/README.md) | 5 (4 positive, 1 negative) | chain, edges: no certificate |
| `std.net.Connection.accept_stream` | [accept-stream/](accept-stream/README.md) | 3 (1 failure, 2 negative) | basic, nest, chain, edges, recipes: no certificate |
| `std.net.connect_unix` | [connect-unix/](connect-unix/README.md) | 13 (8 positive, 3 failure, 2 negative) | - |
| `std.net.listen_unix` | [listen-unix/](listen-unix/README.md) | 11 (5 positive, 4 failure, 2 negative) | - |
| `std.net.Connection.peer_user` | [peer-user/](peer-user/README.md) | 6 (5 positive, 1 negative) | - |
| `std.net.set_keepalive` | [set-keepalive/](set-keepalive/README.md) | 16 (9 positive, 5 failure, 2 negative) | - |
| `std.net.Connection.set_no_delay` | [set-no-delay/](set-no-delay/README.md) | 7 (5 positive, 2 negative) | - |
| `std.net.UdpSocket.join_multicast` | [join-multicast/](join-multicast/README.md) | 15 (6 positive, 7 failure, 2 negative) | - |
| `std.net.UdpSocket.leave_multicast` | [leave-multicast/](leave-multicast/README.md) | 7 (3 positive, 3 failure, 1 negative) | edges: as `join_multicast` |
| `std.net.UdpSocket.send_all` | [send-all/](send-all/README.md) | 22 (18 positive, 1 failure, 3 negative) | - |
| `std.net.UdpSocket.receive_some` | [receive-some/](receive-some/README.md) | 18 (14 positive, 1 failure, 3 negative) | - |
| `std.net.parse_ip` | [parse-ip/](parse-ip/README.md) | 31 (21 positive, 8 failure, 2 negative) | - |
| `std.net.parse_cidr` | [parse-cidr/](parse-cidr/README.md) | 32 (23 positive, 7 failure, 2 negative) | - |
| `stages`: every item | [stages-test-needs-net.cases.toml](stages-test-needs-net.cases.toml) | 11 (11 negative) | - |
| `stages`: `listen`, `bind`, `connect_quic`, `listen_tls`, `listen_quic` | [stages-fake-network-refuses.cases.toml](stages-fake-network-refuses.cases.toml) | 5 (5 positive) | - |
| `stages`: `free_port`, `is_free` | [stages-fake-network-gives-no-port.cases.toml](stages-fake-network-gives-no-port.cases.toml) | 2 (2 positive) | - |
| `types`: `listen`, `connect`, `bind`, `free_port`, `is_free` | [types.matrix.toml](types.matrix.toml) | 15 (15 positive) | - |
| `types`: `connect_tls`, `connect_quic`, `listen_tls`, `listen_quic` | [types-secure.cases.toml](types-secure.cases.toml) | 5 (5 failure) | - |
| `places`: `listen`, `connect`, `bind`, `free_port`, `is_free` | [places.matrix.toml](places.matrix.toml) | 25 (25 positive) | - |
| `places`: `listen`, `connect`, `bind`, `free_port`, `is_free` | [places-in-a-test.cases.toml](places-in-a-test.cases.toml) | 5 (5 positive) | - |
| `places`: `connect_tls`, `connect_quic`, `listen_tls`, `listen_quic` | [places-secure.matrix.toml](places-secure.matrix.toml) | 20 (20 failure) | - |
| `mix`: `listen`, `connect`, `bind` | [mix-with-a-host-limit.cases.toml](mix-with-a-host-limit.cases.toml) | 3 (3 positive) | - |
| `mix`: `free_port`, `is_free` | [mix-with-list-methods.cases.toml](mix-with-list-methods.cases.toml) | 2 (2 positive) | - |
| `mix`: `connect_tls`, `connect_quic` | [mix-with-a-deadline.cases.toml](mix-with-a-deadline.cases.toml) | 2 (2 failure) | - |
| `mix`: `listen_tls`, `listen_quic` | [mix-certificate-from-files.cases.toml](mix-certificate-from-files.cases.toml) | 2 (2 failure) | - |
| `mix`: `listen`, `bind`, `free_port`, `is_free`, `connect`, `connect_quic` | [mix-a-plan-record-on-the-fake-network.cases.toml](mix-a-plan-record-on-the-fake-network.cases.toml) | 6 (6 positive) | - |
| `mix`: `connect`, `set_no_delay`, `set_keepalive`, `peer_user`, `peer_certificate`, `client_cert` | [mix-clients-in-tasks-waited-in-order.cases.toml](mix-clients-in-tasks-waited-in-order.cases.toml) | 6 (6 positive) | - |
| `mix`: `listen`, `connect`, `bind` | [mix-denied-inside-a-limit-not-outside.matrix.toml](mix-denied-inside-a-limit-not-outside.matrix.toml) | 9 (9 failure) | - |
| `mix`: `connect_tls`, `connect_quic`, `listen_tls`, `listen_quic`, `set_keepalive`, `join_multicast`, `leave_multicast` | [mix-errors-matched-in-catch-arms.cases.toml](mix-errors-matched-in-catch-arms.cases.toml) | 7 (7 failure) | - |
| `mix`: `join_multicast`, `leave_multicast` | [mix-groups-from-settings-records.cases.toml](mix-groups-from-settings-records.cases.toml) | 2 (2 failure) | - |
| `mix`: `listen_unix`, `connect_unix` | [mix-unix-socket-inside-a-host-limit.cases.toml](mix-unix-socket-inside-a-host-limit.cases.toml) | 2 (2 failure) | - |

Counts are this group's own files and table rows; the cases the conformance suite already has are linked from each item's README.
