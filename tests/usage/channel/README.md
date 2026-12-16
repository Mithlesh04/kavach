# channel

`Channel<T>(capacity: n)` gives two ends, a `Sender<T>` and a `Receiver<T>`, that pass values between tasks in order. `take` gives a `Taken<T>`: `Item(value: T)` or `Closed`; `try_take` gives a `T?` and never waits. `one_sender: true` makes a channel only one task puts into. Copies of an end share the channel. Spec [9.4](../../../docs/spec/09-concurrency/04-channels.md#94-channels).

## Dimensions

| File | Dimension | Check | About |
|---|---|---|---|
| [limits.cases.toml](limits.cases.toml) | limits | positive, 3 rows | capacity 1, 2 and 1000 hold exactly that many |
| [limits-past.cases.toml](limits-past.cases.toml) | limits | failure, 2 rows | a capacity of 0 or -1 worked out while running panics |
| n/a | literals | | a channel has no literal: it is made with `Channel<T>(capacity: n)`, in `declare` |
| [declare.cases.toml](declare.cases.toml) | declare | positive, 7 rows | ways to make the ends, `one_sender: true` and `false` among them, and `Sender<T>`, `Receiver<T>`, `Taken<T>` written as types |
| [declare-past.cases.toml](declare-past.cases.toml) | declare | negative, 2 rows | `one_sender` given a value that isn't a `Bool` |
| [declare-one-sender-from-a-task](declare-one-sender-from-a-task.kav) | declare | positive | a one-sender channel fed by a task on several cores, taken in order |
| [declare-arguments-in-any-order.cases.toml](declare-arguments-in-any-order.cases.toml) | declare | positive, 3 rows | `one_sender:` and `capacity:` in any order |
| n/a | convert | | the spec defines no conversion to or from a channel |
| n/a | ops | | the spec defines no operator on a channel |
| [shapes.matrix.toml](shapes.matrix.toml) | shapes | positive, matrix | each item type of values.toml, the sized ones too (not floats: `==` on floats worked out while running warns, 1.8) × no, one or two values |

## Items

| Item | Folder |
|---|---|
| `sender.put` | [put](put/README.md) |
| `sender.try_put` | [try-put](try-put/README.md) |
| `sender.close` | [close](close/README.md) |
| `receiver.take` | [take](take/README.md) |
| `receiver.try_take` | [try-take](try-take/README.md) |

Already in the conformance tests ([tests/conformance/09-concurrency](../../conformance/09-concurrency/README.md)): `channel-capacity-is-at-least-one` (capacity 0 written as a number), `channel-end-copies-share-the-channel`, `channels-carry-unions-optionals-and-tuples`, `a-const-channel-end-cannot-be-replaced`, `unused-channel-names-warn`.

The stage cases are in the items: [put](put/README.md) at every core count, with take's pipeline. A capacity below 1 written as a number, or a `const` set to one, is a compile error (9.4, as a count is in 4.9): [limits-written.cases.toml](limits-written.cases.toml) and [limits-written-const](limits-written-const.kav).
