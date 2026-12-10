# std.net.bind

`net.bind(address) -> UdpSocket ! NetError` makes a UDP socket at `address`. `sock.send(data, to)` sends one datagram, and `sock.receive()` waits for the next, `Datagram(data:, from:)`. A datagram may get lost, come twice or out of order. It needs `Net`. See [spec 14.10](../../../../docs/spec/14-standard-library/10-net.md).

| Case | Category | Check | About |
|---|---|---|---|
| [basic-any-free-port](basic-any-free-port.kav) | basic | positive | port 0 picks a free port, named by the address |
| [conformance: udp-carries-datagrams](../../../conformance/14-standard-library/udp-carries-datagrams.kav) | basic | positive | a datagram there and back |
| n/a | forms | | not required for a function |
| n/a | layout | | made by the tool from the other cases (format.md); no line break changes what the call means |
| [inputs.cases.toml](inputs.cases.toml) | inputs | positive, 3 rows | the address as a literal and as text joined two ways |
| [types.matrix.toml](../types.matrix.toml) | types | positive, 3 combinations | gives a `UdpSocket`, kept with its type written, as an optional and in a list: combinations `func=bind` |
| [nest-address-of-a-new-socket](nest-address-of-a-new-socket.kav) | nest | positive | the socket used inside an expression |
| [chain-send-to-itself](chain-send-to-itself.kav) | chain | positive | send to its own address, receive, read the sender |
| [places.matrix.toml](../places.matrix.toml) | places | positive, 5 combinations | in a function with `uses Net`, a spawned task, a lambda, a `match` arm and a `for` loop: combinations `func=bind` |
| [places-in-a-test.cases.toml](../places-in-a-test.cases.toml) | places | positive, 1 row | in a `test` block given `uses Net`: row `std.net.bind` |
| [mix-with-a-host-limit.cases.toml](../mix-with-a-host-limit.cases.toml) | mix | positive, 1 row | inside `uses Net(host: "127.0.0.1")`, which allows its addresses: row `std.net.bind` |
| [mix-sockets-from-tasks-into-a-set](mix-sockets-from-tasks-into-a-set.kav) | mix | positive | three sockets bound in tasks, their addresses gathered in a set |
| [mix-a-plan-record-on-the-fake-network.cases.toml](../mix-a-plan-record-on-the-fake-network.cases.toml) | mix | positive, 1 row | in a `test` block given `Net = fake`, with an address from a record with a default and an optional field: row `std.net.bind` |
| [mix-denied-inside-a-limit-not-outside.matrix.toml](../mix-denied-inside-a-limit-not-outside.matrix.toml) | mix | failure, 3 combinations | `Denied` inside `uses Net(host: "localhost")`, directly, in a spawned task and in a lambda, matched in a `catch` arm; the same call outside works: combinations `func=bind` |
| [edges-datagrams-stay-apart](edges-datagrams-stay-apart.kav) | edges | positive | two datagrams are never joined: each that comes is whole, lost or not |
| [conformance: net-udp-sockets-join-and-leave-multicast-groups](../../../conformance/14-standard-library/net-udp-sockets-join-and-leave-multicast-groups.kav) | edges | positive | multicast groups |
| [fails.cases.toml](fails.cases.toml) | fails | failure, 2 rows | an address without a port, or with a port past 65535 |
| [conformance: net-timeouts-set-deadlines](../../../conformance/14-standard-library/net-timeouts-set-deadlines.kav) | fails | failure | `receive` past its deadline |
| [conformance: net-joining-an-address-that-is-no-group-fails](../../../conformance/14-standard-library/net-joining-an-address-that-is-no-group-fails.kav) | fails | failure | joining text that is no group |
| [misuse-port-as-a-number](misuse-port-as-a-number.kav) | misuse | negative | a port number in place of the address text |
| [misuse-pub-fn-without-uses-net](misuse-pub-fn-without-uses-net.kav) | misuse | negative | a `pub fn` that binds without `uses Net` |
| [recipes-sum-counter-datagrams](recipes-sum-counter-datagrams.kav) | recipes | positive | a collector adds up counter datagrams; `Stages: check`, as a datagram may be lost |
| [recipes-one-socket-per-player](recipes-one-socket-per-player.kav) | recipes | positive | one socket per player, each on its own port |
| [recipes-an-uppercase-service](recipes-an-uppercase-service.kav) | recipes | positive | answers checked only for what UDP keeps true: each is a word sent |
| [stages-test-needs-net.cases.toml](../stages-test-needs-net.cases.toml), row `std.net.bind` | stages | negative | `main` has every capability; a `test` block without `uses Net` is refused at check |
| [stages-fake-network-refuses.cases.toml](../stages-fake-network-refuses.cases.toml), row `std.net.bind` | stages | positive | under `kavach test` with `Net = fake` it fails, and nothing goes on the network |
