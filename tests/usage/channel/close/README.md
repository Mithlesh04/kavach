# sender.close

`send.close()` says no more values will come. Values already in the channel can still be taken; then `take()` gives `Taken.Closed` and a `for` over the receiver ends. Closing it again does nothing. Spec [9.4](../../../../docs/spec/09-concurrency/04-channels.md#94-channels).

| Case | Category | Check | About |
|---|---|---|---|
| [basic-close-ends-the-loop](basic-close-ends-the-loop.kav) | basic | positive | the `for` over the receiver ends |
| n/a | inputs | | takes nothing |
| n/a | nest | | gives nothing |
| n/a | chain | | gives nothing |
| [edges-close-twice-keeps-values](edges-close-twice-keeps-values.kav) | edges | positive | a second close does nothing; values stay |
| [misuse-close-the-receiver](misuse-close-the-receiver.kav) | misuse | negative | the `Receiver` has no `close` |
| [recipes-worker-stops-when-the-queue-closes](recipes-worker-stops-when-the-queue-closes.kav) | recipes | positive | a worker's loop ends when the queue closes |
| [recipes-two-stage-pipeline](recipes-two-stage-pipeline.kav) | recipes | positive | each stage of a pipeline closes its output |
| [recipes-close-after-every-worker](recipes-close-after-every-worker.kav) | recipes | positive | closed once every worker has ended |
| n/a | stages | | nothing in it is known while compiling; closing with takers at every core count is in take's [mix-pipeline.matrix.toml](../take/mix-pipeline.matrix.toml) |
| n/a | forms | | one way to write it: a method call on its end of the channel |
| n/a | layout | | made by the tool from the other cases |
| [../put/types.matrix.toml](../put/types.matrix.toml) | types | positive, matrix | a channel of each item type closed after one value |
| n/a | places | | a method call goes wherever its end of the channel does; the recipes and mix cases put it in tasks, loops and functions |
| [../put/types.matrix.toml](../put/types.matrix.toml) | mix | positive, matrix | with `match` on `Taken.Closed` |
| [mix.cases.toml](mix.cases.toml) | mix | positive, 8 rows | by a task after `while`, in a `match` arm with `break`, before `try_put` and before `fail`, through a record field, a lambda and `?.`, and by a `Drop` when `within` stops the producer |
| n/a | fails | | it never fails: closing again does nothing (9.4) |

Already in the conformance tests ([tests/conformance/09-concurrency](../../../conformance/09-concurrency/README.md)): `a-closed-channel-is-closed-for-every-copy`, `put-into-a-closed-channel-panics`, `try-put-never-waits` (a closed channel gives `false`).
