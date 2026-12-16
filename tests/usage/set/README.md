# set

Sets, `Set<T>`: each value held once, in the order first added ([2.2](../../../docs/spec/02-types/02-collections.md)). A set is made with `Set.of(…)` or `Set.capacity(n)`, and may say in its type how many values it holds at most, `Set<T, max: n>`. Values are compared as `==` compares, with 0.0 and -0.0 one value and NaN one value. Two sets are equal when they hold the same values in any order, and a set has no order ([1.8](../../../docs/spec/01-basics/08-operators.md)). Its methods are in [14.2](../../../docs/spec/14-standard-library/02-built-in-methods.md), and it prints as `Set.of(1, 2)` ([1.11](../../../docs/spec/01-basics/11-how-values-are-printed.md)).

The dimension files are at the top; each method has a folder.

| Item or file | Category or dimension | Cases | About |
|---|---|---|---|
| [limits.cases.toml](limits.cases.toml) | limits | positive, 7 rows | `max` limits: empty, one, full, a value added again, max 0 |
| [limits-past.cases.toml](limits-past.cases.toml) | limits | negative, 3 rows | `Set.of(1, 2, 3)` past its `max` |
| [limits-equal-values-count-once](limits-equal-values-count-once.kav) | limits | positive | three written values, two different, fit max 2 |
| [limits-full.cases.toml](limits-full.cases.toml) | limits | failure, 4 rows | a new value in a full set panics |
| [literals.cases.toml](literals.cases.toml) | literals | positive, 12 rows | `Set.of` of every kind of value, as they print |
| [literals-past.cases.toml](literals-past.cases.toml) | literals | negative, 4 rows | values of two types, a list for a set, `none` |
| [declare.cases.toml](declare.cases.toml) | declare | positive, 5 rows | `let` and `const`, every spelling of the type |
| [convert.cases.toml](convert.cases.toml) | convert | positive, 4 rows | to a sorted list, to text, joined |
| [convert-from-list](convert-from-list.kav) | convert | positive | a list's items added one by one |
| [convert-limit.cases.toml](convert-limit.cases.toml) | convert | positive, 4 rows | a plain set made limited with `catch` |
| [ops.cases.toml](ops.cases.toml) | ops | positive, 8 rows | `==` in any order, of lists, sets, tuples and zeros |
| [ops-nan](ops-nan.kav) | ops | positive | NaN held once |
| [ops-refused.cases.toml](ops-refused.cases.toml) | ops | negative, 3 rows | no order, a change to a `const`, a value of another type |
| [edges-two-sets.cases.toml](edges-two-sets.cases.toml) | edges | positive, 24 rows | `union`, `intersection` and `difference` with empty sides, the same values, nothing shared, other orders, zeros |
| [edges-two-sets-with-nan](edges-two-sets-with-nan.kav) | edges | positive | NaN is one value in a set, so a union holds it once, an intersection keeps it and a difference takes it out. |
| [edges-no-limit-on-a-new-set.cases.toml](edges-no-limit-on-a-new-set.cases.toml) | edges | positive, 4 rows | what the three give has no limit, though the set they are called on is full |
| [inputs-two-sets.cases.toml](inputs-two-sets.cases.toml) | inputs | positive, 6 rows | the second set written out, the same variable, a call's result, a field, a dict's entry; a frozen first set |
| [misuse-two-sets.cases.toml](misuse-two-sets.cases.toml) | misuse | negative, 9 rows | a list or a value for a set, values of another type, `\|`, `&`, `+`, `-`, two sets at once |
| [limits-bound-past.cases.toml](limits-bound-past.cases.toml) | limits | negative, 3 rows | a limit in the type past 4,294,967,294, or below 0 |
| [shapes.matrix.toml](shapes.matrix.toml) | shapes | positive, matrix | value types (with `Bytes` and the sized types of values.toml) × limits × fill × nesting × let/const, pairwise |
| [shapes-nested.matrix.toml](shapes-nested.matrix.toml) | shapes | positive, matrix | values that carry their own numbers (a list of at most 2 or exactly 3, a dict, a set, `Bytes<len: 2>`, fixed places) × the limit × fill × let/const, pairwise, with a value past its own limit as the bad value |
| [add/](add/README.md) | method | 17 cases | `set.add` |
| [all/](all/README.md) | method | 17 cases | `set.all` |
| [any/](any/README.md) | method | 18 cases | `set.any` |
| [capacity/](capacity/README.md) | method | 26 cases | `Set.capacity(n)` |
| [contains/](contains/README.md) | method | 16 cases | `set.contains` |
| [count/](count/README.md) | method | 18 cases | `set.count` |
| [difference/](difference/README.md) | method | 28 cases | the values only the first set has |
| [filter/](filter/README.md) | method | 16 cases | `set.filter` |
| [find/](find/README.md) | method | 18 cases | `set.find` |
| [fold/](fold/README.md) | method | 9 cases | one value made from all the items |
| [for-each/](for-each/README.md) | method | 14 cases | `set.for_each` |
| [intersection/](intersection/README.md) | method | 28 cases | the values in both sets |
| [is-empty/](is-empty/README.md) | method | 14 cases | `set.is_empty` |
| [is-full/](is-full/README.md) | method | 15 cases | `set.is_full` |
| [len/](len/README.md) | method | 17 cases | `set.len` |
| [map/](map/README.md) | method | 18 cases | `set.map` |
| [of/](of/README.md) | method | 24 cases | `Set.of(…)` |
| [remove/](remove/README.md) | method | 15 cases | `set.remove` |
| [sum/](sum/README.md) | method | 21 cases | `set.sum` |
| [to-list/](to-list/README.md) | method | 18 cases | `set.to_list` |
| [union/](union/README.md) | method | 36 cases | the values in either set |

Conformance tests this group doesn't copy: [sets-hold-each-value-once](../../conformance/14-standard-library/sets-hold-each-value-once.kav), [sets-hold-equal-values-once](../../conformance/14-standard-library/sets-hold-equal-values-once.kav), [set-readded-value-goes-last](../../conformance/14-standard-library/set-readded-value-goes-last.kav), [copies-of-maps-and-sets-keep-their-items](../../conformance/02-types/copies-of-maps-and-sets-keep-their-items.kav), [a-float-key-has-one-place](../../conformance/02-types/a-float-key-has-one-place.kav), [sets-and-maps-have-no-order](../../conformance/01-basics/sets-and-maps-have-no-order.kav), [equality-compares-contents](../../conformance/01-basics/equality-compares-contents.kav), [a-limit-may-leave-out-item-types](../../conformance/02-types/a-limit-may-leave-out-item-types.kav).
