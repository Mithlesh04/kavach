# sender.try_put

`send.try_put(v) -> Bool` adds `v` if the channel has room and gives `true`. When it is full or closed, or its receivers are all gone, it gives `false` at once and `v` is let go. It never waits. Spec [9.4](../../../../docs/spec/09-concurrency/04-channels.md#94-channels).

| Case | Category | Check | About |
|---|---|---|---|
| [basic-room-gives-true](basic-room-gives-true.kav) | basic | positive | room, so `true` |
| n/a | inputs | | takes one value, as `put` does: see [put/inputs.cases.toml](../put/inputs.cases.toml) |
| [nest-in-a-filter](nest-in-a-filter.kav) | nest | positive | `filter` drops the member whose inbox is full |
| n/a | chain | | gives a `Bool`, which has no methods to chain |
| [edges-after-the-receiver-goes](edges-after-the-receiver-goes.kav) | edges | positive | no receiver left, so `false` |
| [misuse-on-the-receiver](misuse-on-the-receiver.kav) | misuse | negative | the `Receiver` has no `try_put` |
| [recipes-drop-log-lines-when-full](recipes-drop-log-lines-when-full.kav) | recipes | positive | log lines that don't fit are counted as dropped |
| [recipes-chat-room-drops-members-who-left](recipes-chat-room-drops-members-who-left.kav) | recipes | positive | members who left or are too slow are dropped |
| [recipes-print-queue-turns-jobs-away](recipes-print-queue-turns-jobs-away.kav) | recipes | positive | a full print queue turns jobs away |
| n/a | stages | | nothing in it is known while compiling: room depends on the takers, and the turns (9.7) make it the same at every stage |
| n/a | forms | | one way to write it: a method call on its end of the channel |
| n/a | layout | | made by the tool from the other cases |
| n/a | types | | it takes a value as `put` does, of the channel's item type; put's types files run each type through a channel |
| n/a | places | | a method call goes wherever its end of the channel does; the recipes and mix cases put it in tasks, loops and functions |
| [mix.cases.toml](mix.cases.toml) | mix | positive, 7 rows | as a `while` condition, in a `map` lambda, in a task, to a dict of inboxes, with record `with`, as a `match` subject, from thread tasks counting drops in a `Shared` |
| n/a | fails | | it never fails or waits: a full or closed channel gives `false` (9.4) |

Already in the conformance tests ([tests/conformance/09-concurrency](../../../conformance/09-concurrency/README.md)): `try-put-never-waits` (full and closed channels), `a-channel-with-no-receivers-takes-nothing`.
