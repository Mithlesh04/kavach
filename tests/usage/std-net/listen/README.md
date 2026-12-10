# std.net.listen

`net.listen(address, reuse_port: Bool = false) -> Listener ! NetError` listens for TCP connections at `address`; port `0` lets the system pick a free one, which `listener.address()` then names. It needs `Net`. See [spec 14.10](../../../../docs/spec/14-standard-library/10-net.md).

| Case | Category | Check | About |
|---|---|---|---|
| [basic-any-free-port](basic-any-free-port.kav) | basic | positive | port 0 picks a free port, named by the address |
| n/a | forms | | not required for a function |
| n/a | layout | | made by the tool from the other cases (format.md); no line break changes what the call means |
| [inputs.cases.toml](inputs.cases.toml) | inputs | positive, 3 rows | the address as a literal, joined text, and with `reuse_port` named |
| [types.matrix.toml](../types.matrix.toml) | types | positive, 3 combinations | gives a `Listener`, kept with its type written, as an optional and in a list: combinations `func=listen` |
| [nest-address-of-a-new-listener](nest-address-of-a-new-listener.kav) | nest | positive | the listener used inside an expression |
| [chain-accept-then-read-text](chain-accept-then-read-text.kav) | chain | positive | accept, read, text and upper in one chain |
| [places.matrix.toml](../places.matrix.toml) | places | positive, 5 combinations | in a function with `uses Net`, a spawned task, a lambda, a `match` arm and a `for` loop: combinations `func=listen` |
| [places-in-a-test.cases.toml](../places-in-a-test.cases.toml) | places | positive, 1 row | in a `test` block given `uses Net`: row `std.net.listen` |
| [mix-with-a-host-limit.cases.toml](../mix-with-a-host-limit.cases.toml) | mix | positive, 1 row | inside `uses Net(host: "127.0.0.1")`, which allows its addresses: row `std.net.listen` |
| [mix-orders-decoded-into-a-record-with-defaults](mix-orders-decoded-into-a-record-with-defaults.kav) | mix | positive | JSON lines decoded into a record with defaults, answered by the `JsonError`'s variant, four client tasks waited in order |
| [mix-a-plan-record-on-the-fake-network.cases.toml](../mix-a-plan-record-on-the-fake-network.cases.toml) | mix | positive, 1 row | in a `test` block given `Net = fake`, with an address from a record with a default and an optional field: row `std.net.listen` |
| [mix-denied-inside-a-limit-not-outside.matrix.toml](../mix-denied-inside-a-limit-not-outside.matrix.toml) | mix | failure, 3 combinations | `Denied` inside `uses Net(host: "localhost")`, directly, in a spawned task and in a lambda, matched in a `catch` arm; the same call outside works: combinations `func=listen` |
| [edges-two-listeners-get-two-ports](edges-two-listeners-get-two-ports.kav) | edges | positive | two listeners at port 0 get different ports |
| [conformance: net-listeners-share-a-port-when-asked](../../../conformance/14-standard-library/net-listeners-share-a-port-when-asked.kav) | edges | positive | `reuse_port: true` |
| [fails.cases.toml](fails.cases.toml) | fails | failure, 3 rows | an address already taken, without a port, or with a port past 65535 |
| [conformance: network-access-keeps-to-its-port](../../../conformance/08-capabilities/network-access-keeps-to-its-port.kav) | fails | failure | `Denied` outside `uses Net(port:)` |
| [misuse-port-as-a-number](misuse-port-as-a-number.kav) | misuse | negative | a port number in place of the address text |
| [misuse-pub-fn-without-uses-net](misuse-pub-fn-without-uses-net.kav) | misuse | negative | a `pub fn` that listens without `uses Net` |
| [recipes-health-check-server](recipes-health-check-server.kav) | recipes | positive | a health-check server answers PING with PONG |
| [recipes-a-tiny-key-value-server](recipes-a-tiny-key-value-server.kav) | recipes | positive | SET and GET, one per connection, kept in a dict |
| [recipes-a-task-for-each-client](recipes-a-task-for-each-client.kav) | recipes | positive | a task spawned for each client |
| [stages-test-needs-net.cases.toml](../stages-test-needs-net.cases.toml), row `std.net.listen` | stages | negative | `main` has every capability; a `test` block without `uses Net` is refused at check |
| [stages-fake-network-refuses.cases.toml](../stages-fake-network-refuses.cases.toml), row `std.net.listen` | stages | positive | under `kavach test` with `Net = fake` it fails, and nothing goes on the network |
