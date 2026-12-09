# channel

`Channel<T>(capacity: n)` gives two ends, a `Sender<T>` and a `Receiver<T>`, that pass values between tasks in order. `take` gives a `Taken<T>`: `Item(value: T)` or `Closed`. Copies of an end share the channel. Spec [9.4](../../../docs/spec/09-concurrency/04-channels.md#94-channels).

## Dimensions

| File | Dimension | Check | About |
|---|---|---|---|
| [limits.cases.toml](limits.cases.toml) | limits | positive, 3 rows | capacity 1, 2 and 1000 hold exactly that many |
| [limits-past.cases.toml](limits-past.cases.toml) | limits | failure, 2 rows | a capacity of 0 or -1 worked out while running panics |
| n/a | literals | | a channel has no literal: it is made with `Channel<T>(capacity: n)`, in `declare` |
| [declare.cases.toml](declare.cases.toml) | declare | positive, 5 rows | ways to make the ends, and `Sender<T>`, `Receiver<T>`, `Taken<T>` written as types |
| n/a | convert | | the spec defines no conversion to or from a channel |
| n/a | ops | | the spec defines no operator on a channel |
| [shapes.matrix.toml](shapes.matrix.toml) | shapes | positive, matrix | each item type of values.toml (not floats: `==` on floats worked out while running warns, 1.8) × no, one or two values |

## Items

| Item | Folder |
|---|---|
| `sender.put` | [put](put/README.md) |
| `sender.try_put` | [try-put](try-put/README.md) |
| `sender.close` | [close](close/README.md) |
| `receiver.take` | [take](take/README.md) |

Already in the conformance tests ([tests/conformance/09-concurrency](../../conformance/09-concurrency/README.md)): `channel-capacity-is-at-least-one` (capacity 0 written as a number; it still expects a panic, which 9.4 now makes a compile error), `channel-end-copies-share-the-channel`, `channels-carry-unions-optionals-and-tuples`, `a-const-channel-end-cannot-be-replaced`, `unused-channel-names-warn`.

The stage cases are in the items: [put](put/README.md) at every core count, with take's pipeline. A capacity below 1 written as a number, or a `const` set to one, is a compile error (9.4, as a count is in 4.9): [limits-written.cases.toml](limits-written.cases.toml) and [limits-written-const](limits-written-const.kav), both not built yet.
