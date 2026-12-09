# sender.put

`send.put(v)` adds `v` to the channel. When the channel already holds `capacity` values it waits until one is taken. Putting into a closed channel, or one whose receivers are all gone, panics. Spec [9.4](../../../../docs/spec/09-concurrency/04-channels.md#94-channels).

| Case | Category | Check | About |
|---|---|---|---|
| [basic-put-then-take](basic-put-then-take.kav) | basic | positive | values come out in the order they were put |
| [inputs.cases.toml](inputs.cases.toml) | inputs | positive, 5 rows | a literal, a variable, an expression, a call, an `if` |
| n/a | nest | | `put` gives nothing |
| n/a | chain | | `put` gives nothing; `.timeout` on it is in the conformance tests |
| [edges-empty-and-unicode-text](edges-empty-and-unicode-text.kav) | edges | positive | empty text and Devanagari text come through unchanged |
| [misuse-wrong-item-type](misuse-wrong-item-type.kav) | misuse | negative | text into a channel of `Int` |
| [recipes-total-orders-from-a-worker](recipes-total-orders-from-a-worker.kav) | recipes | positive | a worker puts order totals, main adds them up |
| [stages-many-senders-every-core-count.matrix.toml](stages-many-senders-every-core-count.matrix.toml) | stages | positive, matrix | 1, 3 or 8 senders of each kind into one channel, in run and build, on 1, 2 and all cores |

Already in the conformance tests ([tests/conformance/09-concurrency](../../../conformance/09-concurrency/README.md)): `channels-pass-values-in-order` (a full channel waits), `put-into-a-closed-channel-panics`, `a-waiting-put-ends-when-the-receivers-go`, `a-channel-with-no-receivers-takes-nothing`, `a-sent-value-is-a-copy`, `timeouts-end-a-wait` (a `put` that runs out of time).
