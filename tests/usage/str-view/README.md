# str-view

`StrView` is part of a string with nothing copied, for parsing: `s.view()` is all of `s`, and a slice of a view is a view ([2.18](../../../docs/spec/02-types/18-text-views.md)). Its methods give views too, until `to_string()` copies the text out. `s.view()` itself is in [string/view](../string/view/README.md), and a builder's view in [text-builder/view](../text-builder/view/README.md).

The tables at the top hold one row per method, for the categories where the methods share a shape; each method's folder links its rows and holds its own cases.

| Item or file | Category or dimension | Cases | About |
|---|---|---|---|
| [basic.cases.toml](basic.cases.toml) | basic | positive, 14 rows | the simplest use of each method |
| [inputs.cases.toml](inputs.cases.toml) | inputs | positive, 15 rows | views from a builder and from slices; arguments worked out, from calls and slices |
| [nest.cases.toml](nest.cases.toml) | nest | positive, 14 rows | each method inside arithmetic, a list, a filter, an `if` or a conversion |
| [chain.cases.toml](chain.cases.toml) | chain | positive, 8 rows | each method that gives a view, a `Char` or a `String`, chained on |
| [edges.cases.toml](edges.cases.toml) | edges | positive, 37 rows | empty, one, only spaces, Japanese and Thai, slices past the end and of slices |
| [misuse.cases.toml](misuse.cases.toml) | misuse | negative, 14 rows | wrong arguments, `view(a, b)`, a view used as a `Bool` or a `String` |
| [fails.cases.toml](fails.cases.toml) | fails | failure, 3 rows | an index past the end or negative, a step of 0, worked out while running |
| [stages.cases.toml](stages.cases.toml) | stages | negative, 2 rows | the same index and step written in the code, refused while compiling |
| [len/](len/README.md) | method | 2 cases + table rows | `str-view.len` |
| [is-empty/](is-empty/README.md) | method | 2 cases + table rows | `str-view.is_empty` |
| [index/](index/README.md) | method | 3 cases + table rows | `str-view.index`: `v[i]`, `v[#k]` |
| [slice/](slice/README.md) | method | 2 cases + table rows | `str-view.slice`: `v[start:end:step]` |
| [trim/](trim/README.md) | method | 3 cases + table rows | `str-view.trim` |
| [trim-start/](trim-start/README.md) | method | 3 cases + table rows | `str-view.trim_start` |
| [trim-end/](trim-end/README.md) | method | 3 cases + table rows | `str-view.trim_end` |
| [split/](split/README.md) | method | 4 cases + table rows | `str-view.split` |
| [lines/](lines/README.md) | method | 3 cases + table rows | `str-view.lines` |
| [find/](find/README.md) | method | 4 cases + table rows | `str-view.find` |
| [starts-with/](starts-with/README.md) | method | 3 cases + table rows | `str-view.starts_with` |
| [ends-with/](ends-with/README.md) | method | 3 cases + table rows | `str-view.ends_with` |
| [contains/](contains/README.md) | method | 2 cases + table rows | `str-view.contains` |
| [to-string/](to-string/README.md) | method | 3 cases + table rows | `str-view.to_string` |

## Not covered yet

- **The dimensions** (`limits`, `literals`, `declare`, `convert`, `ops`): a view has no literal, is made by `view()` and slices, converts with `to_string()`, `Int(v)` and the other conversions from text, and compares with `==` and `<` to views and `String`s (2.18). They belong with the other type dimension tables.
- **What the spec leaves open** for a view's `split` and `lines`: an empty view, an empty separator, a line break at the end, and `\r\n`. 2.18 doesn't say they follow `String`'s rules (14.2), so these edges are left out.
