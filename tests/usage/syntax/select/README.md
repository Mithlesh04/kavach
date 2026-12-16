# select

`select { arms }` waits on several channels at once and runs the arm of the first wait that can go on. An arm is `p = receive.take() => …` (the pattern a name, `_`, or `Taken.Item(p)` with `p` matching every value), `receive.take() => …`, `send.put(v) => …`, `after d => …` (a `Duration`) or `else => …` (when every `Taken.Item(…)` arm is left out, as its channel is closed and empty). The channels, the put values and `after`'s duration are worked out first, in the order written; then the arms are tried in the order written. A `select` is an expression, and `select` and `after` are words only there. Spec [9.10](../../../../docs/spec/09-concurrency/10-select.md#910-waiting-on-several-channels).

| Case | Category | Check | About |
|---|---|---|---|
| [basic-take-or-give-up](basic-take-or-give-up.kav) | basic | positive | a take arm runs when its channel holds a value, beside an `after` arm |
| [forms.cases.toml](forms.cases.toml) | forms | positive, 13 rows | `Taken.Item(n)`, by field name, by the bare field name, `Taken.Item(_)`, a name for the whole `Taken`, `_`, no pattern, a put arm, an `after` arm, an `else` arm, as a value, block arms, `continue` in an arm |
| [layout.cases.toml](layout.cases.toml) | layout | positive, 6 rows | on one line with a last comma, arms on lines, comments between arms, block arms over lines, tabs, CR LF line ends |
| [inputs.cases.toml](inputs.cases.toml) | inputs | positive, 8 rows | the channel from a record field or a list item; the put value from an expression or a call; `after` a named `Duration`, a whole-number variable with a unit, a sum, a call |
| [inputs-after-in-parentheses.cases.toml](inputs-after-in-parentheses.cases.toml) | inputs | positive, 3 rows | `after` a difference in parentheses, one below 0, a record's field |
| [types-every-value.matrix.toml](types-every-value.matrix.toml) | types | positive; matrix, pairwise | a channel of every type of values.toml × a take arm, the `select` as a typed value, a put arm |
| [types.cases.toml](types.cases.toml) | types | positive, 8 rows | tuples and records taken apart in `Taken.Item(…)`, a union matched in the arm, optionals (`none` is an item), lists, dicts, a generic function, channels of different types in one `select` |
| [nest.cases.toml](nest.cases.toml) | nest | positive, 4 rows | as a call's argument, in arithmetic, in another `select`'s arm, in a lambda given to `map` |
| [chain.cases.toml](chain.cases.toml) | chain | positive, 3 rows | `(select …)` then `upper`, `abs`, `map` |
| [places.cases.toml](places.cases.toml) | places | positive, 6 rows | a function's last expression, a `while` loop merging two channels, a `for` loop, a spawned block, a `match` arm, a record's method |
| [mix.cases.toml](mix.cases.toml) | mix | positive, 5 rows | `catch` in an arm, `if let` on a channel of optionals, pushing onto a list until `else`, a union with a guard in the arm, `break` out of a `for` |
| [edges.cases.toml](edges.cases.toml) | edges | positive, 8 rows | `after 0.ms` beside a ready arm, written first or last; a day-long `after`; one closed channel in two arms; a put and a take on one channel; six arms with the fifth ready; six rounds with every arm ready; `select` and `after` as names |
| [misuse-waits.cases.toml](misuse-waits.cases.toml) | misuse | negative, 4 rows | a take given `.timeout`, `try_put`, `close`, a receiver alone |
| [misuse-a-tasks-wait](misuse-a-tasks-wait.kav) | misuse | negative | a task's `.wait()` is not an arm's wait |
| [misuse-patterns.cases.toml](misuse-patterns.cases.toml) | misuse | negative, 6 rows | a variant, `none`, a range, a `Bool` literal, a literal in a tuple, a literal field in a record, inside `Taken.Item(…)` |
| [misuse-no-wait](misuse-no-wait.kav) | misuse | negative | a `select` with only an `after` arm |
| [misuse-two-else-arms](misuse-two-else-arms.kav) | misuse | negative | a second `else` |
| [misuse-else-with-only-a-put](misuse-else-with-only-a-put.kav) | misuse | negative | an `else` beside only a put arm could never run |
| [misuse-inside-an-update](misuse-inside-an-update.kav) | misuse | negative | a `select` is a wait, refused inside `Shared.update` |
| [misuse-arms-give-different-types](misuse-arms-give-different-types.kav) | misuse | negative | an arm giving an `Int` where the `select` gives a `String` |
| [fails-two-channels-closed-without-else](fails-two-channels-closed-without-else.kav) | fails | failure | both channels closed and empty, no `else`: panics |
| [fails-put-arm-receivers-gone](fails-put-arm-receivers-gone.kav) | fails | failure | a put arm on a channel whose receivers are gone panics, beside `after 0.ms` |
| [fails-waiting-put-when-closed](fails-waiting-put-when-closed.kav) | fails | failure | a `select` waiting to put panics when another task closes the channel |
| [fails-one-sender-select-made-the-sender](fails-one-sender-select-made-the-sender.kav) | fails | failure | a task's put arm makes it a `one_sender` channel's sender, so main's `put` panics |
| [fails-deadlock](fails-deadlock.kav) | fails | failure | a `select` nothing can wake: a deadlock |
| [fails-time-limit-stops-the-wait](fails-time-limit-stops-the-wait.kav) | fails | failure | `within` stops a task waiting in a `select`, and its put arm puts nothing |
| [fails-cancelled-while-waiting](fails-cancelled-while-waiting.kav) | fails | failure | `cancel()` stops a task waiting in a `select`, with nothing put |
| [recipes-urgent-jobs-first](recipes-urgent-jobs-first.kav) | recipes | positive | a worker drains an urgent queue before a normal one, until both are closed |
| [recipes-ask-a-worker-with-a-time-limit](recipes-ask-a-worker-with-a-time-limit.kav) | recipes | positive | each request waits for its answer at most 100 ms |
| [stages-merge-at-every-core-count.matrix.toml](stages-merge-at-every-core-count.matrix.toml) | stages | positive, matrix | two producers of every spawn kind merged until both are closed, in run and build, on 1, 2 and all cores, repeated |

Already in the conformance tests ([tests/conformance/09-concurrency](../../../conformance/09-concurrency/README.md)): `a-select-runs-the-first-arm-that-can-go-on`, `a-select-works-out-its-waits-first`, `a-select-waits-until-an-arm-can-go-on`, `a-select-take-arm-gets-closed`, `a-select-leaves-out-closed-item-arms`, `a-select-with-every-arm-left-out-panics`, `a-select-put-into-a-closed-channel-panics`, `a-select-after-arm-runs-when-its-time-passes`, `a-select-after-zero-never-waits`, `a-select-break-leaves-the-loop-around-it`, `a-select-arm-waits-on-a-channel` (`try_take()` and a pattern on a put), `a-select-pattern-matches-every-taken` (`Taken.Item(5)`, `Taken.Closed`), `a-select-else-needs-an-item-arm` (a second `after`, an `else` with no item arm).
