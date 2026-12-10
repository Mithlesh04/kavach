# receiver.try_take

`receive.try_take() -> T?` gives the next value if one is there, and `none` at once when the channel is empty, or closed and empty. It never waits, so a task with other work can look for messages between its steps. As optionals don't nest, a `none` put into a `Channel<T?>` also comes out as `none`. Spec [9.4](../../../../docs/spec/09-concurrency/04-channels.md#94-channels).

| Case | Category | Check | About |
|---|---|---|---|
| [basic-take-what-is-there](basic-take-what-is-there.kav) | basic | positive | the value put, then `none` |
| n/a | forms | | one way to write it: a method call on the receiving end |
| n/a | layout | | made by the tool from the other cases |
| n/a | inputs | | takes nothing |
| [types.cases.toml](types.cases.toml) | types | positive, 10 rows | text, `Char`, `Bool`, a sized number, a list, dict, set, tuple, record and union variant |
| [nest-in-a-default](nest-in-a-default.kav) | nest | positive | inside `??` and `+` |
| [chain-optional-method](chain-optional-method.kav) | chain | positive | `?.upper()` on what it gives |
| [places-in-a-spawned-task](places-in-a-spawned-task.kav) | places | positive | in a spawned task that drains the channel |
| [mix.cases.toml](mix.cases.toml) | mix | positive, 10 rows | a `match` with `none` and a guard, `fail` with `try` and `catch`, a lambda, an optional record field, a dict of receivers, a generic function, `while true` with `break`, after a producer task, union variants beside `none`, a module constant |
| [edges.cases.toml](edges.cases.toml) | edges | positive, 5 rows | closed and empty, closed with values left, a `none` that was put, a full channel, empty and Unicode text |
| [misuse-on-the-sender](misuse-on-the-sender.kav) | misuse | negative | the `Sender` has no `try_take` |
| [misuse-optional-used-as-the-value](misuse-optional-used-as-the-value.kav) | misuse | negative | an `Int?` used as an `Int` |
| n/a | fails | | it never fails or waits: an empty or closed channel gives `none` (9.4) |
| [recipes-drain-the-inbox-each-frame](recipes-drain-the-inbox-each-frame.kav) | recipes | positive | a game loop takes every waiting message each frame |
| [recipes-workers-drain-a-job-queue](recipes-workers-drain-a-job-queue.kav) | recipes | positive | workers drain a queue without waiting |
| [recipes-newest-setting-each-frame](recipes-newest-setting-each-frame.kav) | recipes | positive | only the newest update is kept each frame |
| n/a | stages | | nothing in it is known while compiling: what is in the channel depends on the puts while running |
