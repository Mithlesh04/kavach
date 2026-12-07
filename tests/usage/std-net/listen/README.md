# std.net.listen

`net.listen(address, reuse_port: Bool = false) -> Listener ! NetError` listens for TCP connections at `address`; port `0` lets the system pick a free one, which `listener.address()` then names. It needs `Net`. See [spec 14.10](../../../../docs/spec/14-standard-library/10-net.md).

| Case | Category | Check | About |
|---|---|---|---|
| [basic-any-free-port](basic-any-free-port.kav) | basic | positive | port 0 picks a free port, named by the address |
| n/a | forms | | not required for a function |
| [inputs.cases.toml](inputs.cases.toml) | inputs | positive, 3 rows | the address as a literal, joined text, and with `reuse_port` named |
| [nest-address-of-a-new-listener](nest-address-of-a-new-listener.kav) | nest | positive | the listener used inside an expression |
| [chain-accept-then-read-text](chain-accept-then-read-text.kav) | chain | positive | accept, read, text and upper in one chain |
| [edges-two-listeners-get-two-ports](edges-two-listeners-get-two-ports.kav) | edges | positive | two listeners at port 0 get different ports |
| [conformance: net-listeners-share-a-port-when-asked](../../../conformance/14-standard-library/net-listeners-share-a-port-when-asked.kav) | edges | positive | `reuse_port: true` |
| [fails.cases.toml](fails.cases.toml) | fails | failure, 3 rows | an address already taken, without a port, or with a port past 65535 |
| [conformance: network-access-keeps-to-its-port](../../../conformance/08-capabilities/network-access-keeps-to-its-port.kav) | fails | failure | `Denied` outside `uses Net(port:)` |
| [misuse-port-as-a-number](misuse-port-as-a-number.kav) | misuse | negative | a port number in place of the address text |
| [misuse-pub-fn-without-uses-net](misuse-pub-fn-without-uses-net.kav) | misuse | negative | a `pub fn` that listens without `uses Net` |
| [recipes-health-check-server](recipes-health-check-server.kav) | recipes | positive | a health-check server answers PING with PONG |
| [stages-test-needs-net.cases.toml](../stages-test-needs-net.cases.toml), row `std.net.listen` | stages | negative | `main` has every capability; a `test` block without `uses Net` is refused at check |
| [stages-fake-network-refuses.cases.toml](../stages-fake-network-refuses.cases.toml), row `std.net.listen` | stages | positive | under `kavach test` with `Net = fake` it fails, and nothing goes on the network |
