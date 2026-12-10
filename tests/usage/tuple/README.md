# tuple

Tuples, `(A, B, …)`: a fixed number of items, each with its own type, written `(200, "OK")` and read by position, `pair.0`, or taken apart, `const (code, message) = pair` ([2.3](../../../docs/spec/02-types/03-tuples.md)). Tuples compare item by item, `==` and order alike ([1.8](../../../docs/spec/01-basics/08-operators.md)); they print as written ([1.11](../../../docs/spec/01-basics/11-how-values-are-printed.md)); patterns are in [1.12](../../../docs/spec/01-basics/12-destructuring.md) and tuple assignment in [1.14](../../../docs/spec/01-basics/14-tuple-assignment.md). A tuple has no methods, so this group has dimension files only.

| Item or file | Category or dimension | Cases | About |
|---|---|---|---|
| [limits.cases.toml](limits.cases.toml) | limits | positive, rows from values | a pair of each whole-number type's smallest and largest value |
| [limits-past.cases.toml](limits-past.cases.toml) | limits | negative, 4 rows | an item that doesn't fit its type |
| [limits-many-items](limits-many-items.kav) | limits | positive | twelve items of mixed types: no limit on how many (2.25) |
| [limits-one-item-in-brackets](limits-one-item-in-brackets.kav) | limits | positive | `(5)` is the Int 5: there is no one-item tuple |
| [limits-one-item-with-a-comma](limits-one-item-with-a-comma.kav) | limits | negative | `(5,)` is a compile error |
| [literals.cases.toml](literals.cases.toml) | literals | positive, 11 rows | items of many kinds, nested, quoted and Unicode text, as they print |
| [layout.matrix.toml](layout.matrix.toml) | layout | positive, matrix | every type of values.toml as the first item × 8 layouts (one line, own lines, closing on the last line, first on the opening line, commas first, comment lines, a blank line, after `=`), pairwise |
| [declare.cases.toml](declare.cases.toml) | declare | positive, 6 rows | `let`, `const`, with and without the type |
| [declare-destructure.cases.toml](declare-destructure.cases.toml) | declare | positive, 6 rows | patterns: names, `_`, list patterns inside, defaults, rest |
| [convert.cases.toml](convert.cases.toml) | convert | positive, 4 rows | to JSON arrays |
| [convert-dict-to-pairs](convert-dict-to-pairs.kav) | convert | positive | a dict's entries as tuples, sorted by value |
| [ops.cases.toml](ops.cases.toml) | ops | positive, 16 rows | `==`, order, chains, `.0`, sort, max, sets |
| [ops-change.cases.toml](ops-change.cases.toml) | ops | positive, 5 rows | setting an item, `+=`, the whole tuple, two places at once |
| [ops-refused.cases.toml](ops-refused.cases.toml) | ops | negative, 3 rows | order of sets inside, other sizes, other item types |
| [ops-set-item-of-const](ops-set-item-of-const.kav) | ops | negative | an item of a `const` tuple |
| [shapes.matrix.toml](shapes.matrix.toml) | shapes | positive, matrix | item types (with `Bytes` and the sized types of values.toml) × second item × nesting (list, dict key, set) × let/const, pairwise |
| [mix-with-features.cases.toml](mix-with-features.cases.toml) | mix | positive, 12 rows | returned and taken apart, dict values in `for` patterns, dict keys, `match` with a guard, tuple assignment in `while`, after `try`, from tasks, `sort_by` and `enumerate`, an optional with `if let` and `??`, a record field with `with`, an example, a generic bound |
| [conformance: tuples](../../conformance/02-types/tuples.kav) | declare | positive | a tuple taken apart |
| [conformance: tuple-items-are-read-by-position](../../conformance/02-types/tuple-items-are-read-by-position.kav) | ops | positive | `.0`, `.1`, `==`, sort |
| [conformance: a-tuple-has-no-item-past-its-size](../../conformance/02-types/a-tuple-has-no-item-past-its-size.kav) | ops | negative | `pair.2` |
| [conformance: tuple-items-must-have-their-types](../../conformance/02-types/tuple-items-must-have-their-types.kav) | declare | negative | an item of another type |
| [conformance: tuple-destructuring-needs-every-item](../../conformance/02-types/tuple-destructuring-needs-every-item.kav) | declare | negative | a pattern with too few names |
| [conformance: const-tuple-names-cannot-change](../../conformance/01-basics/const-tuple-names-cannot-change.kav) | declare | negative | names from a `const` pattern |
| [conformance: tuple-assignment-sets-tuple-fields](../../conformance/01-basics/tuple-assignment-sets-tuple-fields.kav) | ops | positive | swapping two items |
| [conformance: match-tuples](../../conformance/04-control-flow/match-tuples.kav) | ops | positive | tuples in `match` |
| [conformance: list-min-max-of-text-chars-and-tuples](../../conformance/14-standard-library/list-min-max-of-text-chars-and-tuples.kav) | ops | positive | min and max of tuples |
| [conformance: json-schema-of-a-tuple-is-a-compile-error](../../conformance/02-types/json-schema-of-a-tuple-is-a-compile-error.kav) | convert | negative | a tuple has no JSON schema |
