# std.net.connect

`net.connect(address) -> Connection ! NetError` opens a TCP connection to `address`. Its waits have a 30-second deadline unless `.timeout(d)` sets another. It needs `Net`. See [spec 14.10](../../../../docs/spec/14-standard-library/10-net.md).

| Case | Category | Check | About |
|---|---|---|---|
| [basic-ask-and-hear-back](basic-ask-and-hear-back.kav) | basic | positive | send a question, read the answer until the close |
| [conformance: tcp-connections-carry-bytes](../../../conformance/14-standard-library/tcp-connections-carry-bytes.kav) | basic | positive | bytes both ways |
| n/a | forms | | not required for a function |
| [inputs.cases.toml](inputs.cases.toml) | inputs | positive, 3 rows | the address as a variable, a method call and joined text |
| [nest-peer-of-a-new-connection](nest-peer-of-a-new-connection.kav) | nest | positive | the connection used inside a comparison |
| [chain-read-a-menu-into-lines](chain-read-a-menu-into-lines.kav) | chain | positive | read, text and lines in one chain |
| [edges-two-connections-to-one-listener](edges-two-connections-to-one-listener.kav) | edges | positive | two connections to one listener |
| [edges-write-of-no-bytes](edges-write-of-no-bytes.kav) | edges | positive | empty `Bytes` send nothing |
| [conformance: net-a-port-nobody-listens-on-is-refused](../../../conformance/14-standard-library/net-a-port-nobody-listens-on-is-refused.kav) | fails | failure | `Refused` |
| [conformance: net-a-silent-peer-times-out-a-read](../../../conformance/14-standard-library/net-a-silent-peer-times-out-a-read.kav) | fails | failure | `TimedOut` |
| [fails-denied-outside-its-port](fails-denied-outside-its-port.kav) | fails | failure | `Denied` outside `uses Net(port: 9)` |
| [conformance: network-access-keeps-to-its-host](../../../conformance/08-capabilities/network-access-keeps-to-its-host.kav) | fails | failure | `Denied` outside `uses Net(host:)` |
| [misuse-a-listener-for-the-address](misuse-a-listener-for-the-address.kav) | misuse | negative | a `Listener` where the address text goes |
| [misuse-pub-fn-without-uses-net](misuse-pub-fn-without-uses-net.kav) | misuse | negative | a `pub fn` that connects without `uses Net` |
| [recipes-read-a-server-banner](recipes-read-a-server-banner.kav) | recipes | positive | read the code of a server's first line |
| [stages-fake-network-refuses-or-answers](stages-fake-network-refuses-or-answers.kav) | stages | positive | Run for real, connect looks the name up and goes on the network; in a test given Net = fake nothing leaves the machine: the connect is refused, times out or reaches the fake server, and fails no other way. |
| [stages-test-needs-net.cases.toml](../stages-test-needs-net.cases.toml), row `std.net.connect` | stages | negative | `main` has every capability; a `test` block without `uses Net` is refused at check |
