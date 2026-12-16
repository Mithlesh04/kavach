# stream

`Stream<T>`: a source of items that arrive one at a time and are read once. A list, a range or a channel's receiver can be given where a stream is expected; each item goes through every step before the next is read. See spec [2.22](../../../docs/spec/02-types/22-streams.md).

**Partly built** (spec 2.22): the type, reading once, lists and ranges given as streams, and every method in the interpreter. The cases that use a part 2.22 marks not built say `Known-bug: not built (spec 2.22)`: slices (`slice/`, limits.cases.toml), and an endless range refused as a stream. `to_list()` past 1 GB doesn't panic yet either (limits-past.cases.toml). In native code, `flat_map`, `enumerate`, `contains`, `index_of`, `min`, `max`, `join` and a step returned from a function aren't built: those cases say `Only: interp`. The cases use lists and ranges as sources, so none needs files or the network; `fs.lines`, `fs.chunks`, `r.body_chunks()` and `json.items` belong to their modules' groups.

| Item or file | Category or dimension | Cases | About |
|---|---|---|---|
| [declare.cases.toml](declare.cases.toml) | declare | positive, 5 rows | A list, a range, a list variable and a typed constant given where a stream is expected |
| [declare-record-field](declare-record-field.kav) | declare | positive | A record's field can hold a stream, and a list given to it is read item by item. |
| [declare-function-result](declare-function-result.kav) | declare | positive | A function can give back a stream, and nothing is read until the caller reads it. |
| [declare-past.cases.toml](declare-past.cases.toml) | declare | negative, 4 rows | Where a list goes, in a list or tuple, in a lambda |
| [declare-endless.cases.toml](declare-endless.cases.toml) | declare | negative, 2 rows | A range that never ends |
| [convert.cases.toml](convert.cases.toml) | convert | positive, 4 rows | Kept as a list with `to_list()` |
| [ops-past.cases.toml](ops-past.cases.toml) | ops | negative, 7 rows | Printed, compared, indexed, list-only methods. No operator works on a stream; its slice is the item `slice/` |
| [limits.cases.toml](limits.cases.toml) | limits | positive, 3 rows | A slice of a huge range reads only what it needs |
| [limits-past.cases.toml](limits-past.cases.toml) | limits | failure, 2 rows | `to_list()` past 1 GB panics |
| n/a | literals | | A stream has no literal: a list or range given where one is expected becomes one (in declare) |
| [map/](map/README.md) | `stream.map` | 11 | A new stream of `f(item)` |
| [filter/](filter/README.md) | `stream.filter` | 10 | A new stream of the items that pass |
| [flat-map/](flat-map/README.md) | `stream.flat_map` | 9 | A new stream of the items of each list `f(item)` gives |
| [fold/](fold/README.md) | `stream.fold` | 9 | one value made from all the items |
| [enumerate/](enumerate/README.md) | `stream.enumerate` | 9 | A new stream of `(index, item)` pairs |
| [slice/](slice/README.md) | `stream.slice` | 13 | `s[a:b:step]`: some items, counted from the start |
| [sum/](sum/README.md) | `stream.sum` | 12 | Adds up `f(item)` over every item |
| [count/](count/README.md) | `stream.count` | 10 | How many items pass |
| [any/](any/README.md) | `stream.any` | 11 | Whether some item passes; stops at the first |
| [all/](all/README.md) | `stream.all` | 11 | Whether every item passes; stops at the first that fails |
| [find/](find/README.md) | `stream.find` | 11 | The first item that passes, or `none` |
| [find-index/](find-index/README.md) | `stream.find_index` | 10 | The position of the first item that passes, or `none` |
| [contains/](contains/README.md) | `stream.contains` | 10 | Whether an item equals `x` |
| [index-of/](index-of/README.md) | `stream.index_of` | 10 | The position of the first item equal to `x`, or `none` |
| [min/](min/README.md) | `stream.min` | 11 | The smallest item, or `none` |
| [max/](max/README.md) | `stream.max` | 10 | The largest item, or `none` |
| [for-each/](for-each/README.md) | `stream.for_each` | 8 | Calls `f` on every item, in order |
| [join/](join/README.md) | `stream.join` | 11 | Text items with a separator between them |
| [to-list/](to-list/README.md) | `stream.to_list` | 9 | Every item, kept as a list |

A stream read twice is `read-once` (13.6), and a stream in a list, a tuple or a lambda is `wrong-place`, something used where it doesn't go. 13.6 gives no code for `#k` or a negative step on a stream, so those cases mark it `check`.
