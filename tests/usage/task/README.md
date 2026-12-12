# task

A `Task<T>` is what `spawn` gives (spec [9.1](../../../docs/spec/09-concurrency/01-tasks.md#91-tasks)): `wait()` gives its result as `T ! Error`, and `cancel()` stops it ([9.6](../../../docs/spec/09-concurrency/06-timeouts-and-cancellation.md#96-timeouts-and-cancellation)). How tasks are started is in [syntax/spawn](../syntax/spawn/README.md); time limits are in [syntax/within](../syntax/within/README.md) and [syntax/timeout](../syntax/timeout/README.md).

## Dimensions

| File | Dimension | Check | About |
|---|---|---|---|
| n/a | limits | | the spec gives no limit on a task's value or on the number of tasks |
| n/a | literals | | a task has no literal: only `spawn` makes one |
| [declare.cases.toml](declare.cases.toml) | declare | positive, 6 rows | `Task<T>` inferred or written, of several value types, taken from a list |
| n/a | convert | | the spec defines no conversion to or from a task |
| n/a | ops | | the spec defines no operator on a task |

## Combinations

| File | Category | Check | About |
|---|---|---|---|
| [mix-with-features.cases.toml](mix-with-features.cases.toml) | mix | positive, 8 rows | tasks in a list, a dict, a record, an optional, a block, with a channel, in a generic function, and the order 9.7 gives their prints |

## Items

| Item | Folder |
|---|---|
| `task.wait` | [wait](wait/README.md) |
| `task.cancel` | [cancel](cancel/README.md) |
