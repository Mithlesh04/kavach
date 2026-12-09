# receiver.take

`receive.take() -> Taken<T>` gives the next value, in the order they were put, as `Taken.Item(value)`. It waits while the channel is empty, and gives `Taken.Closed` once the channel is closed and empty. `for v in receive` takes values until `Closed`. Spec [9.4](../../../../docs/spec/09-concurrency/04-channels.md#94-channels).

| Case | Category | Check | About |
|---|---|---|---|
| [basic-take-one](basic-take-one.kav) | basic | positive | one value, as `Item(value: 5)` |
| n/a | inputs | | takes nothing |
| [nest-as-match-subject](nest-as-match-subject.kav) | nest | positive | `match receive.take()` |
| n/a | chain | | `Taken` has no methods; `.timeout` on `take` is in [timeout](../../syntax/timeout/README.md) |
| [edges-waits-for-a-producer](edges-waits-for-a-producer.kav) | edges | positive | an empty channel waits while another task puts |
| [mix-pipeline.matrix.toml](mix-pipeline.matrix.toml) | mix | positive, matrix | two stages of every spawn kind, capacity 1 or 3, on 1, 2 and all cores, repeated |
| [misuse-taken-is-not-the-value](misuse-taken-is-not-the-value.kav) | misuse | negative | a `Taken` is not an `Int` |
| [recipes-handle-commands-until-closed](recipes-handle-commands-until-closed.kav) | recipes | positive | commands taken one at a time until the end |
| n/a | stages | | [mix-pipeline.matrix.toml](mix-pipeline.matrix.toml) runs every stage on 1, 2 and all cores, and put's [stages matrix](../put/stages-many-senders-every-core-count.matrix.toml) takes from many senders |

Already in the conformance tests ([tests/conformance/09-concurrency](../../../conformance/09-concurrency/README.md)): `channels-pass-values-in-order`, `a-sent-none-is-not-the-end`, `a-taken-value-is-taken-apart-by-patterns`, `a-for-over-a-channel-takes-values-of-every-kind`, `a-receiver-nobody-closes-deadlocks`, `a-stage-keeps-its-turn-after-a-put`, `timeouts-end-a-wait`.
