# stream

`Stream<T>`: a source of items that arrive one at a time and are read once. A list, a range or a channel's receiver can be given where a stream is expected; each item goes through every step before the next is read. See spec [2.22](../../../docs/spec/02-types/22-streams.md).

**Not built yet** (spec 2.22 says so): every case here is written from the spec and is expected to fail until streams are built. Each `.kav` case says `Known-bug: not built (spec 2.22)`, and each table has a `known_bug` entry for every row. The cases use lists and ranges as sources, so none needs files or the network; `fs.lines`, `fs.chunks`, `r.body_chunks()` and `json.items` belong to their modules' groups.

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
| [map/](map/README.md) | `stream.map` | 8 | A new stream of `f(item)` |
| [filter/](filter/README.md) | `stream.filter` | 7 | A new stream of the items that pass |
| [flat-map/](flat-map/README.md) | `stream.flat_map` | 7 | A new stream of the items of each list `f(item)` gives |
| [enumerate/](enumerate/README.md) | `stream.enumerate` | 7 | A new stream of `(index, item)` pairs |
| [slice/](slice/README.md) | `stream.slice` | 11 | `s[a:b:step]`: some items, counted from the start |
| [sum/](sum/README.md) | `stream.sum` | 10 | Adds up `f(item)` over every item |
| [count/](count/README.md) | `stream.count` | 7 | How many items pass |
| [any/](any/README.md) | `stream.any` | 8 | Whether some item passes; stops at the first |
| [all/](all/README.md) | `stream.all` | 8 | Whether every item passes; stops at the first that fails |
| [find/](find/README.md) | `stream.find` | 8 | The first item that passes, or `none` |
| [find-index/](find-index/README.md) | `stream.find_index` | 7 | The position of the first item that passes, or `none` |
| [contains/](contains/README.md) | `stream.contains` | 8 | Whether an item equals `x` |
| [index-of/](index-of/README.md) | `stream.index_of` | 8 | The position of the first item equal to `x`, or `none` |
| [min/](min/README.md) | `stream.min` | 9 | The smallest item, or `none` |
| [max/](max/README.md) | `stream.max` | 8 | The largest item, or `none` |
| [for-each/](for-each/README.md) | `stream.for_each` | 6 | Calls `f` on every item, in order |
| [join/](join/README.md) | `stream.join` | 9 | Text items with a separator between them |
| [to-list/](to-list/README.md) | `stream.to_list` | 7 | Every item, kept as a list |

The error code for reading a stream twice, for `#k` or a negative step, and for a stream in a list, a tuple or a lambda, is not in spec 13.6's table; these cases mark it `check`.
