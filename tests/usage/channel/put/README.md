# sender.put

`send.put(v)` adds `v` to the channel. When the channel already holds `capacity` values it waits until one is taken. Putting into a closed channel, or one whose receivers are all gone, panics, and so does a put from a second task into a channel made with `one_sender: true`. Spec [9.4](../../../../docs/spec/09-concurrency/04-channels.md#94-channels).

| Case | Category | Check | About |
|---|---|---|---|
| [basic-put-then-take](basic-put-then-take.kav) | basic | positive | values come out in the order they were put |
| [inputs.cases.toml](inputs.cases.toml) | inputs | positive, 5 rows | a literal, a variable, an expression, a call, an `if` |
| n/a | nest | | `put` gives nothing |
| n/a | chain | | `put` gives nothing; `.timeout` on it is in the conformance tests |
| [edges-empty-and-unicode-text](edges-empty-and-unicode-text.kav) | edges | positive | empty text and Devanagari text come through unchanged |
| [misuse-wrong-item-type](misuse-wrong-item-type.kav) | misuse | negative | text into a channel of `Int` |
| [recipes-total-orders-from-a-worker](recipes-total-orders-from-a-worker.kav) | recipes | positive | a worker puts order totals, main adds them up |
| [recipes-fan-out-lines-to-two-workers](recipes-fan-out-lines-to-two-workers.kav) | recipes | positive | lines shared out to two workers |
| [recipes-progress-of-a-download](recipes-progress-of-a-download.kav) | recipes | positive | progress messages of a download |
| [stages-many-senders-every-core-count.matrix.toml](stages-many-senders-every-core-count.matrix.toml) | stages | positive, matrix | 1, 3 or 8 senders of each kind into one channel, in run and build, on 1, 2 and all cores |
| n/a | forms | | one way to write it: a method call on its end of the channel |
| n/a | layout | | made by the tool from the other cases |
| [types.matrix.toml](types.matrix.toml) | types | positive, matrix | every built-in value type, capacity 1 or 4, pairwise |
| [types.cases.toml](types.cases.toml) | types | positive, 6 rows | lists, dicts, sets, tuples, and optionals, `none` among them |
| [places-in-a-lambda](places-in-a-lambda.kav) | places | positive | inside a lambda given to `for_each` |
| [mix-union-messages](mix-union-messages.kav) | mix | positive | a union's variants, matched until `Stop` |
| [mix-one-sender.cases.toml](mix-one-sender.cases.toml) | mix | positive, 4 rows | on a channel made with `one_sender: true`: `try_put` when full, records from a task on cores drained with `try_take`, two takers, closed by another task |
| [mix-producers-and-consumers.matrix.toml](mix-producers-and-consumers.matrix.toml) | mix | positive, matrix | 11 ways to put (`for`, `if`, `while` with `break`, a guarded `match` arm, record fields, `if let`, a dict's values, one or three tasks, `within`, `try` with `.timeout`) × 6 consumers (sum, count, `take` with `break` and a guard, sorted, a task), pairwise |
| [fails-after-close](fails-after-close.kav) | fails | failure | a put after `close` panics |
| [fails-second-task-on-a-one-sender-channel](fails-second-task-on-a-one-sender-channel.kav) | fails | failure | on a channel made with `one_sender: true`, a put from a task other than the first one that put panics |
| [misuse-types.cases.toml](misuse-types.cases.toml) | misuse | negative, 7 rows | a value of the wrong type for seven item types |

Already in the conformance tests ([tests/conformance/09-concurrency](../../../conformance/09-concurrency/README.md)): `channels-pass-values-in-order` (a full channel waits), `put-into-a-closed-channel-panics`, `a-waiting-put-ends-when-the-receivers-go`, `a-channel-with-no-receivers-takes-nothing`, `a-sent-value-is-a-copy`, `timeouts-end-a-wait` (a `put` that runs out of time).
