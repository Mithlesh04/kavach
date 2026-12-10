# std.net.UdpSocket.send_all

`sock.send_all(datagrams: [Datagram]) ! NetError` sends each datagram, in order, as one datagram to the address in its `from`, so one batch may go to many addresses. Every address is checked against `uses Net(host:, port:)` and looked up before any datagram is sent: one not allowed fails with `Denied`, one that can't be found with `Failed`, and then nothing was sent. An empty list sends nothing and doesn't wait. It has the usual 30-second deadline. Using a socket needs `Net`. See [spec 14.10](../../../../docs/spec/14-standard-library/10-net.md#datagrams-in-batches).

What a receiver gets may be lost, so the cases print what was sent, never what came, except where it holds for whatever came.

| Case | Category | Check | About |
|---|---|---|---|
| [basic-two-datagrams](basic-two-datagrams.kav) | basic | positive | two datagrams to one address in one call |
| [conformance: net-udp-batches-carry-many-datagrams](../../../conformance/14-standard-library/net-udp-batches-carry-many-datagrams.kav) | basic | conformance | 10,000 datagrams sent and echoed in batches |
| n/a | forms | | one way to call it |
| n/a | layout | | made by the tool from the other cases (format.md); no line break changes what the call means |
| [inputs.cases.toml](inputs.cases.toml) | inputs | positive, 3 rows | the list as a literal, a call result and an expression |
| [types-a-list-with-its-type-written](types-a-list-with-its-type-written.kav) | types | positive | a `[Datagram]` with its type written, from text's bytes and `Bytes` of numbers |
| n/a | nest | | it gives no value to use inside an expression |
| n/a | chain | | it gives no value to chain |
| [places.cases.toml](places.cases.toml) | places | positive, 5 rows | in a function with `uses Net`, a spawned task, a lambda, a `match` arm and a `for` loop |
| [mix-with-other-features.cases.toml](mix-with-other-features.cases.toml) | mix | positive, 3 rows | inside a host limit that allows it, a batch built in a `for` loop over a dict, answers made by changing only `data` |
| [edges.cases.toml](edges.cases.toml) | edges | positive, 3 rows | one datagram, one to each of many addresses, a hundred in one call |
| [conformance: net-udp-batches-check-every-address-first](../../../conformance/14-standard-library/net-udp-batches-check-every-address-first.kav) | edges | conformance | an empty list sends nothing |
| [fails-an-address-without-a-port](fails-an-address-without-a-port.kav) | fails | failure | an address without a port fails the call, and nothing was sent |
| [conformance: net-udp-batches-check-every-address-first](../../../conformance/14-standard-library/net-udp-batches-check-every-address-first.kav) | fails | conformance | `Denied` for an address a host limit doesn't allow, and nothing was sent |
| [misuse-one-datagram-not-in-a-list](misuse-one-datagram-not-in-a-list.kav) | misuse | negative | one `Datagram` in place of a list |
| [misuse-its-result-used](misuse-its-result-used.kav) | misuse | negative | its result used as a value |
| [misuse-pub-fn-without-uses-net](misuse-pub-fn-without-uses-net.kav) | misuse | negative | a `pub fn` that sends without `uses Net` |
| [recipes-state-to-every-player](recipes-state-to-every-player.kav) | recipes | positive | a game server sends one state to every player |
| [recipes-a-message-in-numbered-pieces](recipes-a-message-in-numbered-pieces.kav) | recipes | positive | a message cut into numbered 10-byte datagrams |
| [recipes-resend-to-players-who-did-not-answer](recipes-resend-to-players-who-did-not-answer.kav) | recipes | positive | the state sent again to players that didn't acknowledge it |
| [stages-fake-network](stages-fake-network.kav) | stages | positive | under `with Net = fake`, `bind` fails first, so nothing is sent |
