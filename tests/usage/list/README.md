# list

Lists, `[T]` or `List<T>`: items of one type, in order, read by position ([2.2](../../../docs/spec/02-types/02-collections.md)). A list may say in its type how many items it holds at most, `[T]<max: n>`, or exactly, `[T]<len: n>`. Indexing and slicing are in [2.19](../../../docs/spec/02-types/19-indexing-and-slicing.md), equality and order in [1.8](../../../docs/spec/01-basics/08-operators.md), printing in [1.11](../../../docs/spec/01-basics/11-how-values-are-printed.md), taking a list apart in [1.12](../../../docs/spec/01-basics/12-destructuring.md), and the methods in [14.2](../../../docs/spec/14-standard-library/02-built-in-methods.md).

The dimension files are at the top; each method has a folder.

| Item or file | Category or dimension | Cases | About |
|---|---|---|---|
| [limits.cases.toml](limits.cases.toml) | limits | positive, 9 rows | `max` limits: empty, one, full, max 0, nested, Unicode |
| [limits-fixed-length.cases.toml](limits-fixed-length.cases.toml) | limits | positive, 5 rows | `len` lists hold exactly n items |
| [limits-past.cases.toml](limits-past.cases.toml) | limits | negative, 7 rows | literals that don't fit their `max` or `len` |
| [limits-full.cases.toml](limits-full.cases.toml) | limits | failure, 3 rows | push or `+=` onto a full list panics |
| [limits-max-past](limits-max-past.kav) | limits | negative | A limit past 4,294,967,294 in a list's type is a compile error |
| [literals.cases.toml](literals.cases.toml) | literals | positive, 14 rows | list literals of every item type, as they print |
| [literals-past.cases.toml](literals-past.cases.toml) | literals | negative, 5 rows | items that don't fit the list's item type |
| [literals-if-and-for.cases.toml](literals-if-and-for.cases.toml) | literals | positive, 13 rows | `if`, `else if`, `if let` and `for` items: no item for a false `if`, one a round, nested, a block body, a loop of its own with `break` |
| [literals-if-and-for-refused.cases.toml](literals-if-and-for-refused.cases.toml) | literals | negative, 5 rows | `break` and `continue` in an item's `for`, items of another type |
| [literals-if-and-for-in-order](literals-if-and-for-in-order.kav) | literals | positive | plain, `if` and `for` items in the order written |
| [literals-if-and-for-with-try](literals-if-and-for-with-try.kav) | literals | positive | `try` inside a `for` item fails the whole function |
| [literals-if-and-for-labels.cases.toml](literals-if-and-for-labels.cases.toml) | literals | negative, 3 rows | a label, `on cores` or `on threads(2)` before a list literal's `for` |
| [layout.matrix.toml](layout.matrix.toml) | layout | positive, matrix | every type of values.toml × 13 layouts (empty, one, two, four items; own lines with and without a trailing comma, closing on the last line, first on the opening line, commas first, comment lines, a blank line, after `=`), pairwise |
| [layout-edges.matrix.toml](layout-edges.matrix.toml) | layout | positive, matrix | each whole-number and sized type's smallest, largest and sample value × 3 layouts over lines, pairwise |
| [layout-if-and-for-items.cases.toml](layout-if-and-for-items.cases.toml) | layout | positive, 7 rows | `if` and `for` items over lines: `else` and `{` on the next line inside `[ … ]`, a body over lines, a method on the next line, a condition broken after `and`, commas first, comments |
| [layout-breaks.cases.toml](layout-breaks.cases.toml) | layout | negative, 2 rows | items on their own lines with no comma between them |
| [declare.cases.toml](declare.cases.toml) | declare | positive, 9 rows | `let` and `const`, every spelling of the type |
| [declare-past.cases.toml](declare-past.cases.toml) | declare | negative, 3 rows | `[Int, len: 3]`, conversions without `try` |
| [declare-destructure-call](declare-destructure-call.kav) | declare | positive | a function's list of lists taken apart with defaults |
| [declare-len-from-literal](declare-len-from-literal.kav) | declare | positive | A function's number parameter `n` is worked out from list literals, each giving its length |
| [convert.cases.toml](convert.cases.toml) | convert | positive, 9 rows | ranges, bytes, sets and text to lists, and back |
| [convert-limit.cases.toml](convert-limit.cases.toml) | convert | positive, 7 rows | a plain list made limited with `catch` |
| [convert-try-fixed-length](convert-try-fixed-length.kav) | convert | positive | `try List<Float, len: 3>(values)` in a function |
| [convert-fixed-length-to-plain](convert-fixed-length-to-plain.kav) | convert | positive | a `[Float]<len: 3>` given where a plain list is expected, then pushed to |
| [ops.cases.toml](ops.cases.toml) | ops | positive, 20 rows | `+`, `==`, order, indexing, `#k`, slices |
| [ops-change.cases.toml](ops-change.cases.toml) | ops | positive, 10 rows | setting items and slices, `+=`, `op=`, tuple assignment |
| [ops-refused.cases.toml](ops-refused.cases.toml) | ops | negative, 5 rows | const slices, written negative index, known index past the end, order of sets |
| [ops-panics.cases.toml](ops-panics.cases.toml) | ops | failure, 6 rows | indexes out of range, slice lengths, a step of 0 |
| [limits-bound-past.cases.toml](limits-bound-past.cases.toml) | limits | negative, 6 rows | a limit in the type past 4,294,967,294, or below 0 |
| [shapes.matrix.toml](shapes.matrix.toml) | shapes | positive, matrix | item types (with `Bytes` and the sized types of values.toml: widths, a range, places, a length) × limits × fill × nesting × let/const, pairwise |
| [shapes-nested.matrix.toml](shapes-nested.matrix.toml) | shapes | positive, matrix | items that carry their own numbers (a list of at most 2 or exactly 3, a dict, a set, a ring, `Bytes<len: 2>`, fixed places) × the limit × fill × let/const, pairwise, with an item past its own limit as the bad value |
| [mix-with-features.cases.toml](mix-with-features.cases.toml) | mix | positive, 11 rows | a rest pattern with `if let`, `+=` in a `for` with `continue`, a union payload read with `#1`, `get` with `?.` and `??`, slices in a dict, a `max` list filled in `while`, a checked index in an error function, a list of tasks, tuple assignment of nested items, `==` in a generic function, slices joined in an example |
| [mix-if-and-for-items.cases.toml](mix-if-and-for-items.cases.toml) | mix | positive, 6 rows | `if` and `for` items with record fields in a template, dict values with `??`, a `match` with a guard, a lambda, a spawned task, a generic function with `if let` |
| [all/](all/README.md) | method | 15 cases | `list.all` |
| [any/](any/README.md) | method | 15 cases | `list.any` |
| [capacity/](capacity/README.md) | method | 18 cases | `List.capacity(n)` |
| [contains/](contains/README.md) | method | 21 cases | `list.contains` |
| [count/](count/README.md) | method | 16 cases | `list.count` |
| [count-by/](count-by/README.md) | method | 16 cases | `list.count_by` |
| [describe/](describe/README.md) | method | 14 cases | `list.describe` |
| [enumerate/](enumerate/README.md) | method | 14 cases | `list.enumerate` |
| [filled/](filled/README.md) | method | 16 cases | `List<T, len: n>.filled(v)` |
| [filter/](filter/README.md) | method | 17 cases | `list.filter` |
| [find/](find/README.md) | method | 17 cases | `list.find` |
| [find-index/](find-index/README.md) | method | 16 cases | `list.find_index` |
| [find-last-index/](find-last-index/README.md) | method | 16 cases | `list.find_last_index` |
| [first/](first/README.md) | method | 16 cases | `list.first` |
| [flat-map/](flat-map/README.md) | method | 13 cases | `list.flat_map` |
| [fold/](fold/README.md) | method | 61 cases | one value made from all the items |
| [for-each/](for-each/README.md) | method | 14 cases | `list.for_each` |
| [get/](get/README.md) | method | 19 cases | `list.get` |
| [group-by/](group-by/README.md) | method | 16 cases | `list.group_by` |
| [index/](index/README.md) | operator | 54 cases | `list.index`: `xs[i]`, `xs[#k]` |
| [index-of/](index-of/README.md) | method | 18 cases | `list.index_of` |
| [inner-join/](inner-join/README.md) | method | 17 cases | `list.inner_join` |
| [is-empty/](is-empty/README.md) | method | 17 cases | `list.is_empty` |
| [is-full/](is-full/README.md) | method | 12 cases | `list.is_full` |
| [join/](join/README.md) | method | 16 cases | `list.join` |
| [last/](last/README.md) | method | 16 cases | `list.last` |
| [left-join/](left-join/README.md) | method | 14 cases | `list.left_join` |
| [len/](len/README.md) | method | 18 cases | `list.len` |
| [map/](map/README.md) | method | 19 cases | `list.map` |
| [max/](max/README.md) | method | 17 cases | `list.max` |
| [max-by/](max-by/README.md) | method | 16 cases | `list.max_by` |
| [mean/](mean/README.md) | method | 16 cases | `list.mean` |
| [median/](median/README.md) | method | 15 cases | `list.median` |
| [min/](min/README.md) | method | 17 cases | `list.min` |
| [min-by/](min-by/README.md) | method | 16 cases | `list.min_by` |
| [parallel-map/](parallel-map/README.md) | method | 18 cases | `list.parallel_map`: each item in a task of its own, results in order |
| [pivot/](pivot/README.md) | method | 16 cases | `list.pivot` |
| [pop/](pop/README.md) | method | 14 cases | `list.pop` |
| [push/](push/README.md) | method | 17 cases | `list.push` |
| [sort/](sort/README.md) | method | 18 cases | `list.sort` |
| [sort-by/](sort-by/README.md) | method | 17 cases | `list.sort_by` |
| [std/](std/README.md) | method | 16 cases | `list.std` |
| [sum/](sum/README.md) | method | 18 cases | `list.sum` |
| [swap/](swap/README.md) | method | 17 cases | `list.swap` |
| [unique/](unique/README.md) | method | 18 cases | `list.unique` |
| [unique-by/](unique-by/README.md) | method | 15 cases | `list.unique_by` |
| [var/](var/README.md) | method | 17 cases | `list.var` |
| [insert/](insert/README.md) | method | 11 cases | `list.insert` |
| [remove/](remove/README.md) | method | 13 cases | `list.remove` |
| [remove-many/](remove-many/README.md) | method | 21 cases | `list.remove_many` |
| [misuse-no-order.cases.toml](misuse-no-order.cases.toml) | misuse | negative, 5 rows | `sort`, `min`, `max`, `sort_by`, `min_by` of dicts and records |
