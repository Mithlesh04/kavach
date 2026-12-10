# ring.contains

`r.contains(x: T) -> Bool` says whether the ring holds a value equal to `x`, compared as `==` compares (1.8). An item the ring dropped is no longer in it ([2.2](../../../../docs/spec/02-types/02-collections.md)).

| Case | Category | Check | About |
|---|---|---|---|
| [basic-seen-recently](basic-seen-recently.kav) | basic | positive | a held value and a dropped one |
| n/a | forms | | it has one form: the method call |
| n/a | layout | | made by the tool from the other cases |
| [inputs.cases.toml](inputs.cases.toml) | inputs | positive, 5 rows | literal, dropped, expression, own item, method result |
| [types.matrix.toml](types.matrix.toml) | types | positive, matrix | every built-in value type; empty, one, full, and the sample dropped as the oldest |
| [nest-in-filter](nest-in-filter.kav) | nest | positive | inside a filter's lambda |
| n/a | chain | | it gives a `Bool`, which has no methods to chain here |
| n/a | places | | a method call is an expression: nest and recipes show it in lambdas, loops and functions |
| n/a | mix | | the recipes use it with other features |
| [edges.cases.toml](edges.cases.toml) | edges | positive, 9 rows | empty, size 0, Unicode, case, none, lists and tuples by value, largest UInt8 |
| [misuse-includes](misuse-includes.kav) | misuse | negative | `includes` names `contains` |
| [misuse-wrong-value-type](misuse-wrong-value-type.kav) | misuse | negative | text asked of a ring of numbers |
| n/a | fails | | it never fails while running |
| [recipes-skip-songs-played-lately](recipes-skip-songs-played-lately.kav) | recipes | positive | songs played lately are skipped |
| [recipes-drop-repeated-message-ids](recipes-drop-repeated-message-ids.kav) | recipes | positive | repeats among the last three ids dropped |
| [recipes-mark-recently-opened-files](recipes-mark-recently-opened-files.kav) | recipes | positive | recently opened files marked |
| n/a | stages | | nothing in it is checked while compiling: it never fails, so a known ring and one worked out while running give the same |
| [conformance: a-ring-pushed-many-times-keeps-its-order](../../../conformance/02-types/a-ring-pushed-many-times-keeps-its-order.kav) | basic | positive | contains after a hundred pushes |
| [conformance: ring-holds-records](../../../conformance/02-types/ring-holds-records.kav) | edges | positive | records by value, one dropped |
