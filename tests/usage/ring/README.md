# ring

Rings, `Ring<T, max: n>`: the last `n` items pushed, oldest first. When a ring is full, `push` drops the oldest item, where a full list would panic. `Ring<T, max: n>()`, or `Ring()` where the variable's type says it, makes an empty one; `Ring<T, max: n>(items)` and `Ring.capacity(n, items)` keep the last `n` of `items`. A ring prints as a list, but it is a type of its own, not a list ([2.2](../../../docs/spec/02-types/02-collections.md)). Its methods are in [14.2](../../../docs/spec/14-standard-library/02-built-in-methods.md), and its order in [1.8](../../../docs/spec/01-basics/08-operators.md).

The dimension files are at the top; each method has a folder.

| Item or file | Category or dimension | Cases | About |
|---|---|---|---|
| [limits.cases.toml](limits.cases.toml) | limits | positive, 11 rows | empty, room left, full, one past, size 1 and 0, Unicode, Int8, lists |
| [literals.cases.toml](literals.cases.toml) | literals | positive, 10 rows | every way to make one, as it prints |
| [literals-past.cases.toml](literals-past.cases.toml) | literals | negative, 3 rows | first items that aren't a list of the item type |
| [declare.cases.toml](declare.cases.toml) | declare | positive, 6 rows | `let` and `const`, `Ring()`, `Ring<T, max: n>(…)`, a plain `Ring<T>` |
| [declare-past.cases.toml](declare-past.cases.toml) | declare | negative, 3 rows | a list, a set or another ring given to a ring variable |
| [convert.cases.toml](convert.cases.toml) | convert | positive, 7 rows | to a list, to text, into smaller and larger rings |
| [ops.cases.toml](ops.cases.toml) | ops | positive, 10 rows | `==`, `!=`, order item by item, chains, in tuples and lists |
| [ops-refused.cases.toml](ops-refused.cases.toml) | ops | negative, 2 rows | comparing a ring with a list, or rings of other item types |
| [limits-bound-past.cases.toml](limits-bound-past.cases.toml) | limits | negative, 3 rows | a limit in the type past 4,294,967,294, or below 0 |
| [shapes.matrix.toml](shapes.matrix.toml) | shapes | positive, matrix | item types (with `Bytes` and the sized types of values.toml) × size × first items × nesting × let/const, pairwise |
| [shapes-nested.matrix.toml](shapes-nested.matrix.toml) | shapes | positive, matrix | items that carry their own numbers (a list of at most 2 or exactly 3, a dict, a set, a ring, `Bytes<len: 2>`, fixed places) × the size × fill × let/const, pairwise, with an item past its own limit as the bad value |
| [capacity/](capacity/README.md) | method | 17 cases | `Ring.capacity(n)` |
| [contains/](contains/README.md) | method | 19 cases | `ring.contains` |
| [first/](first/README.md) | method | 17 cases | `ring.first` |
| [get/](get/README.md) | method | 18 cases | `ring.get` |
| [is-empty/](is-empty/README.md) | method | 13 cases | `ring.is_empty` |
| [is-full/](is-full/README.md) | method | 13 cases | `ring.is_full` |
| [last/](last/README.md) | method | 16 cases | `ring.last` |
| [len/](len/README.md) | method | 16 cases | `ring.len` |
| [push/](push/README.md) | method | 20 cases | `ring.push` |
| [to-list/](to-list/README.md) | method | 15 cases | `ring.to_list` |
| [conformance: lists-bytes-and-rings-have-an-order](../../conformance/01-basics/lists-bytes-and-rings-have-an-order.kav) | ops | positive | `<` between two rings |
