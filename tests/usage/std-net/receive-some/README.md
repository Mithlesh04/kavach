# std.net.UdpSocket.receive_some

`sock.receive_some() -> [Datagram] ! NetError` waits for at least one datagram, then gives every one already waiting, up to 64, in the order they came. It waits as `receive` does, for as long as it takes, unless `.timeout(d)` says otherwise. A batch carries exactly what `receive` one at a time would, with the same losses, copies and reordering UDP always has. Using a socket needs `Net`. See [spec 14.10](../../../../docs/spec/14-standard-library/10-net.md#datagrams-in-batches).

A datagram may be lost, so every case that runs waits with a `.timeout(d)` and takes `[]` when nothing came, and prints only what holds for whatever came: each datagram whole, from the address it was sent from, at most 64 at a time. No case prints an address or a count that a lost datagram would change.

| Case | Category | Check | About |
|---|---|---|---|
| [basic-what-came-from-itself](basic-what-came-from-itself.kav) | basic | positive | a datagram sent to itself, given back in a list with its sender |
| [conformance: net-udp-batches-carry-many-datagrams](../../../conformance/14-standard-library/net-udp-batches-carry-many-datagrams.kav) | basic | conformance | 10,000 datagrams echoed in batches |
| n/a | forms | | one way to call it |
| n/a | layout | | made by the tool from the other cases (format.md); no line break changes what the call means |
| n/a | inputs | | it takes no arguments |
| [types-a-list-of-datagrams](types-a-list-of-datagrams.kav) | types | positive | a `[Datagram]` with its type written, its fields read as `[Int]` and `[String]` |
| [nest-as-an-argument](nest-as-an-argument.kav) | nest | positive | with its deadline and fallback, as a function's argument |
| [chain-map-then-all](chain-map-then-all.kav) | chain | positive | into `map`, then `all` |
| [places.cases.toml](places.cases.toml) | places | positive, 5 rows | in a function with `uses Net`, a spawned task, a lambda, a `match` arm and a `for` loop |
| [mix-with-other-features.cases.toml](mix-with-other-features.cases.toml) | mix | positive, 3 rows | answered in a `for` loop with `match`, grouped into a dict by sender, read into records with an optional field |
| [edges-at-most-64](edges-at-most-64.kav) | edges | positive | 100 datagrams waiting: one call gives at most 64 |
| [fails-past-its-deadline](fails-past-its-deadline.kav) | fails | failure | nothing sent: `TimedOut` after `.timeout(100.ms)` |
| [misuse-a-count-passed](misuse-a-count-passed.kav) | misuse | negative | a count passed to it |
| [misuse-read-as-one-datagram](misuse-read-as-one-datagram.kav) | misuse | negative | the list read as if it were one `Datagram` |
| [misuse-pub-fn-without-uses-net](misuse-pub-fn-without-uses-net.kav) | misuse | negative | a `pub fn` that receives without `uses Net` |
| [recipes-a-relay](recipes-a-relay.kav) | recipes | positive | a relay sends on all that came with `send_all` |
| [recipes-heartbeats-from-known-senders](recipes-heartbeats-from-known-senders.kav) | recipes | positive | every heartbeat checked to come from a known node |
| [recipes-decode-json-readings](recipes-decode-json-readings.kav) | recipes | positive | datagrams decoded as JSON readings, each one sent |
| [stages-fake-network](stages-fake-network.kav) | stages | positive | under `with Net = fake`, `bind` fails first, so nothing is received |
