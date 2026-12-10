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
| [mix-patterns-and-limits.cases.toml](mix-patterns-and-limits.cases.toml) | mix | positive, 9 rows | into an optional, with `try` and `.timeout`, tuples and records in a `for`, a taker with `within` that ends or is stopped, in a `map` lambda, optionals with `??`, nested union patterns with a guard |
| [misuse-taken-is-not-the-value](misuse-taken-is-not-the-value.kav) | misuse | negative | a `Taken` is not an `Int` |
| [recipes-handle-commands-until-closed](recipes-handle-commands-until-closed.kav) | recipes | positive | commands taken one at a time until the end |
| [recipes-an-account-that-owns-its-balance](recipes-an-account-that-owns-its-balance.kav) | recipes | positive | a task that owns a balance takes commands |
| [recipes-give-up-on-a-slow-quote](recipes-give-up-on-a-slow-quote.kav) | recipes | positive | a take with a time limit gives up on a slow shop |
| n/a | stages | | [mix-pipeline.matrix.toml](mix-pipeline.matrix.toml) runs every stage on 1, 2 and all cores, and put's [stages matrix](../put/stages-many-senders-every-core-count.matrix.toml) takes from many senders |
| [../put/basic-put-then-take](../put/basic-put-then-take.kav) | forms | positive | a `for` over the receiver takes each value until `Closed` |
| n/a | layout | | made by the tool from the other cases |
| [../put/types.matrix.toml](../put/types.matrix.toml) | types | positive, matrix | each item type taken as it was put |
| [../put/types.cases.toml](../put/types.cases.toml) | types | positive, 6 rows | collections and optionals; `none` taken is `Item(value: none)` |
| n/a | places | | a method call goes wherever its end of the channel does; the recipes and mix cases put it in tasks, loops and functions |
| n/a | fails | | it never fails: a closed, empty channel gives `Taken.Closed` (9.4) |

Already in the conformance tests ([tests/conformance/09-concurrency](../../../conformance/09-concurrency/README.md)): `channels-pass-values-in-order`, `a-sent-none-is-not-the-end`, `a-taken-value-is-taken-apart-by-patterns`, `a-for-over-a-channel-takes-values-of-every-kind`, `a-receiver-nobody-closes-deadlocks`, `a-stage-keeps-its-turn-after-a-put`, `timeouts-end-a-wait`.
