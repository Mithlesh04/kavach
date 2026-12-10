# dict.index

`d[key]` reads the value of a key as an optional, `V?`: `none` when the key is missing, so a read never panics. `d[key] = v` adds or changes a key of a `let` dict. A changing method on an entry, `d[key].push(x)`, panics when the key is missing, and adding a key to a dict at its `max` panics. A dict can't be sliced. Spec [2.19](../../../../docs/spec/02-types/19-indexing-and-slicing.md), [2.2](../../../../docs/spec/02-types/02-collections.md).

| Case | Category | Check | About |
|---|---|---|---|
| [basic-read-a-key](basic-read-a-key.kav) | basic | positive | a key that is there prints its value |
| [forms.cases.toml](forms.cases.toml) | forms | positive, 7 rows | a read of a key that is there and one that is missing, with `??`, with `?.`, adding a key, changing a key, a read with a default then set |
| [inputs.cases.toml](inputs.cases.toml) | inputs | positive, 6 rows | a literal key, a `const`, a template, a call's result, a method's result, a `let` set in a branch |
| [types.cases.toml](types.cases.toml) | types | positive, 6 rows | `String`, `Int`, `Char`, tuple and `Bool` keys; `Int`, `String`, `Bool`, `[Int]` and `Float` values |
| [nest.cases.toml](nest.cases.toml) | nest | positive, 6 rows | arithmetic with defaults, a template, an `if let`, a comparison with a value, a list literal, another dict read as the key |
| [chain.cases.toml](chain.cases.toml) | chain | positive, 4 rows | then `upper`, `split`, `is_empty`, `len` through `?.` or `??` |
| [places.cases.toml](places.cases.toml) | places | positive, 5 rows | a function, a lambda, a `for` over the keys, a `match` on the read, a spawned task |
| [mix-count-words-in-a-loop](mix-count-words-in-a-loop.kav) | mix | positive | words counted into a dict in a `for`, read back with `if let` |
| [edges.cases.toml](edges.cases.toml) | edges | positive, 6 rows | an empty dict, the empty key, a Devanagari key, keys that differ in case, a key set again keeps its place, a full dict changes a key it holds |
| [misuse.cases.toml](misuse.cases.toml) | misuse | negative, 3 rows | a read kept as a plain value, a key of another type, setting a key of a `const` |
| [fails.cases.toml](fails.cases.toml) | fails | failure, 2 rows | `push` onto a missing entry, a new key in a full dict |
| [recipes-price-of-an-order](recipes-price-of-an-order.kav) | recipes | positive | an order priced from a menu, unknown items listed |
| [recipes-words-by-first-letter](recipes-words-by-first-letter.kav) | recipes | positive | words grouped by their first letter, a new key or a push |
| [recipes-apply-stock-moves](recipes-apply-stock-moves.kav) | recipes | positive | stock counts read with a default and set back |
| [stages-read-of-a-missing-key-is-not-an-error](stages-read-of-a-missing-key-is-not-an-error.kav) | stages | positive | a missing key of a known dict is `none` at every stage, unlike a list's known index past the end |
| n/a | layout | | made by the tool from the cases above; no line break changes a key |

Also in the dict's tables: adding past a limit in [limits-full.cases.toml](../limits-full.cases.toml), changes by key in [ops-change.cases.toml](../ops-change.cases.toml). `d.get(key)` is in [get](../get/README.md).
