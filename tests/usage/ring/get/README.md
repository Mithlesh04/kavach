# ring.get

`r.get(i: Int) -> T?` is the item at position `i`, counted from the oldest, which is `get(0)`; `none` when `i` is below 0 or not below `len()` ([2.2](../../../../docs/spec/02-types/02-collections.md)).

| Case | Category | Check | About |
|---|---|---|---|
| [basic-oldest-is-zero](basic-oldest-is-zero.kav) | basic | positive | positions 0 and 1 after a drop |
| n/a | forms | | it has one form: the method call |
| n/a | layout | | made by the tool from the other cases |
| [inputs.cases.toml](inputs.cases.toml) | inputs | positive, 5 rows | literal, expression, own item, its length, below 0 |
| [types.matrix.toml](types.matrix.toml) | types | positive, matrix | every built-in value type; empty, one, full, and made from more than it holds |
| [nest-in-a-loop](nest-in-a-loop.kav) | nest | positive | `get(i)` for each position |
| [chain-then-field](chain-then-field.kav) | chain | positive | `get(1)?.text` on records |
| n/a | places | | a method call is an expression: nest and recipes show it in lambdas, loops and functions |
| n/a | mix | | the recipes use it with other features |
| [edges.cases.toml](edges.cases.toml) | edges | positive, 7 rows | empty, one, after a drop, at the size, far past, size 0 |
| [misuse-text-index](misuse-text-index.kav) | misuse | negative | `get("0")` |
| n/a | fails | | it never fails while running |
| [recipes-previous-command](recipes-previous-command.kav) | recipes | positive | the command before the newest |
| [recipes-visits-compared-with-a-week-ago](recipes-visits-compared-with-a-week-ago.kav) | recipes | positive | today against a week ago |
| [recipes-step-through-kept-frames](recipes-step-through-kept-frames.kav) | recipes | positive | kept frames by position, past the end too |
| [stages-known-index-past-the-end](stages-known-index-past-the-end.kav) | stages | positive | a known index past the end compiles and gives none |
| [conformance: ring-empty-and-out-of-range-give-none](../../../conformance/14-standard-library/ring-empty-and-out-of-range-give-none.kav) | edges | positive | get below 0 and past the end |
| [conformance: a-ring-pushed-many-times-keeps-its-order](../../../conformance/02-types/a-ring-pushed-many-times-keeps-its-order.kav) | basic | positive | get after a hundred pushes |
