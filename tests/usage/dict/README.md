# dict

Dicts, `{K: V}` or `Dict<K, V>`: values found by key, kept in the order their keys were first added ([2.2](../../../docs/spec/02-types/02-collections.md)). A dict is written with braces, `{"anna": 31}`, and an empty one `{:}`. It may say in its type how many keys it holds at most, `{K: V}<max: n>`. Reading `d[key]` gives an optional; a dict has no positions, so no slices ([2.19](../../../docs/spec/02-types/19-indexing-and-slicing.md)). Equality is in [1.8](../../../docs/spec/01-basics/08-operators.md), printing in [1.11](../../../docs/spec/01-basics/11-how-values-are-printed.md), taking a dict apart by key in [1.12](../../../docs/spec/01-basics/12-destructuring.md), and `map_values` and `to_list` in [14.2](../../../docs/spec/14-standard-library/02-built-in-methods.md).

The dimension files are at the top; each method has a folder.

| Item or file | Category or dimension | Cases | About |
|---|---|---|---|
| [limits.cases.toml](limits.cases.toml) | limits | positive, 8 rows | `max` limits: empty, one, full, a key set again, max 0, Unicode |
| [limits-past.cases.toml](limits-past.cases.toml) | limits | negative, 4 rows | a literal of 3 keys past its `max`, in each spelling |
| [limits-equal-keys-count-once](limits-equal-keys-count-once.kav) | limits | positive | 0.0 and -0.0 fill one place |
| [limits-full.cases.toml](limits-full.cases.toml) | limits | failure, 4 rows | a new key in a full dict panics |
| [literals.cases.toml](literals.cases.toml) | literals | positive, 12 rows | every kind of key and value, as they print |
| [literals-bracket-keys](literals-bracket-keys.kav) | literals | positive | keys in brackets: a variable, an expression, a call |
| [literals-past.cases.toml](literals-past.cases.toml) | literals | negative, 6 rows | `[K: V]` forms, keys and values of the wrong type |
| [layout.matrix.toml](layout.matrix.toml) | layout | positive, matrix | every value type of values.toml × 12 layouts (empty, one, two entries; own lines with and without a trailing comma, closing on the last line, first on the opening line, a key written twice, a bracketed key over lines, comment lines, a blank line, a block comment), pairwise |
| [declare.cases.toml](declare.cases.toml) | declare | positive, 8 rows | `let` and `const`, every spelling of the type |
| [declare-destructure-nested](declare-destructure-nested.kav) | declare | positive | a dict of dicts taken apart, with a default |
| [declare-destructure-let](declare-destructure-let.kav) | declare | positive | names from a `let` pattern change alone |
| [convert.cases.toml](convert.cases.toml) | convert | positive, 5 rows | keys, values, pairs and text |
| [convert-limit.cases.toml](convert-limit.cases.toml) | convert | positive, 5 rows | a plain dict made limited with `catch` |
| [convert-limited-where-plain](convert-limited-where-plain.kav) | convert | positive | a limited dict given as a plain one keeps its limit |
| [convert-try-in-function](convert-try-in-function.kav) | convert | positive | `try Dict<String, Int, max: 2>(scores)` |
| [ops.cases.toml](ops.cases.toml) | ops | positive, 13 rows | `==` in any order, reading keys of every kind |
| [ops-change.cases.toml](ops-change.cases.toml) | ops | positive, 6 rows | setting and adding keys, `op=`, tuple assignment |
| [ops-entries.cases.toml](ops-entries.cases.toml) | ops | positive, 4 rows | changing the list under a key |
| [ops-refused.cases.toml](ops-refused.cases.toml) | ops | negative, 5 rows | no order, changes to a `const`, a read is optional |
| [limits-bound-past.cases.toml](limits-bound-past.cases.toml) | limits | negative, 3 rows | a limit in the type past 4,294,967,294, or below 0 |
| [shapes.matrix.toml](shapes.matrix.toml) | shapes | positive, matrix | key types × value types (both with `Bytes` and the sized types of values.toml) × limits × fill × nesting × let/const, pairwise |
| [shapes-nested.matrix.toml](shapes-nested.matrix.toml) | shapes | positive, matrix | values that carry their own numbers (a list of at most 2 or exactly 3, a dict, a set, a ring, `Bytes<len: 2>`, fixed places) × the limit × fill × let/const, pairwise, with a value past its own limit as the bad value |
| [capacity/](capacity/README.md) | method | 20 cases | `Dict.capacity(n)` |
| [contains-key/](contains-key/README.md) | method | 18 cases | `dict.contains_key` |
| [get/](get/README.md) | method | 20 cases | `dict.get` |
| [index/](index/README.md) | operator | 51 cases | `dict.index`: `d[key]` |
| [is-empty/](is-empty/README.md) | method | 16 cases | `dict.is_empty` |
| [is-full/](is-full/README.md) | method | 15 cases | `dict.is_full` |
| [keys/](keys/README.md) | method | 18 cases | `dict.keys` |
| [len/](len/README.md) | method | 20 cases | `dict.len` |
| [map-values/](map-values/README.md) | method | 19 cases | `dict.map_values` |
| [merge/](merge/README.md) | method | 71 cases | the keys of both dicts, the second one's values winning |
| [remove/](remove/README.md) | method | 17 cases | `dict.remove` |
| [to-list/](to-list/README.md) | method | 14 cases | `dict.to_list` |
| [values/](values/README.md) | method | 16 cases | `dict.values` |

Conformance tests this group doesn't copy: [a-float-key-has-one-place](../../conformance/02-types/a-float-key-has-one-place.kav), [a-key-set-again-keeps-its-place](../../conformance/02-types/a-key-set-again-keeps-its-place.kav), [a-worked-out-key-goes-in-brackets](../../conformance/02-types/a-worked-out-key-goes-in-brackets.kav), [a-dict-has-no-slices](../../conformance/02-types/a-dict-has-no-slices.kav), [reading-a-dict-entry-gives-an-optional](../../conformance/02-types/reading-a-dict-entry-gives-an-optional.kav), [a-changing-method-on-a-dict-entry-changes-it](../../conformance/02-types/a-changing-method-on-a-dict-entry-changes-it.kav), [a-changing-method-on-a-missing-dict-key-panics](../../conformance/02-types/a-changing-method-on-a-missing-dict-key-panics.kav), [adding-into-a-missing-dict-key-panics](../../conformance/02-types/adding-into-a-missing-dict-key-panics.kav), [setting-a-key-of-a-const-map-is-an-error](../../conformance/02-types/setting-a-key-of-a-const-map-is-an-error.kav), [destructuring-maps](../../conformance/01-basics/destructuring-maps.kav), [equality-compares-contents](../../conformance/01-basics/equality-compares-contents.kav), [collections-print-like-literals](../../conformance/01-basics/collections-print-like-literals.kav).
