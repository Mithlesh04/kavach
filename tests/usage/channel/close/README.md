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
| n/a | stages | | nothing in it is known while compiling; closing with takers at every core count is in take's [mix-pipeline.matrix.toml](../take/mix-pipeline.matrix.toml) |

Already in the conformance tests ([tests/conformance/09-concurrency](../../../conformance/09-concurrency/README.md)): `a-closed-channel-is-closed-for-every-copy`, `put-into-a-closed-channel-panics`, `try-put-never-waits` (a closed channel gives `false`).
