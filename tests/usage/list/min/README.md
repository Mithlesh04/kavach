# list.min

`items.min() -> T?` gives the smallest item, by the order of [1.8](../../../../docs/spec/01-basics/08-operators.md#18-operators), or `none` for an empty list. It is for lists whose items have an order. `NaN` sorts after every number ([14.2](../../../../docs/spec/14-standard-library/02-built-in-methods.md)).

| Case | Category | Check | About |
|---|---|---|---|
| [basic-lowest-score](basic-lowest-score.kav) | basic | positive | the lowest score |
| n/a | forms | | it has one form: the method call |
| n/a | layout | | made by the tool from the other cases |
| [inputs.cases.toml](inputs.cases.toml) | inputs | positive, 4 rows | a call result, a slice, a mapped list, `+` |
| [nest-each-row](nest-each-row.kav) | nest | positive | min inside map |
| [chain-cheapest-price](chain-cheapest-price.kav) | chain | positive | map, then min |
| n/a | places | | a method call is an expression: nest and recipes show it in lambdas, loops and functions |
| n/a | mix | | the recipes use it with other features |
| [edges.cases.toml](edges.cases.toml) | edges | positive, 8 rows | one, equal, Int and Int8 limits, UInt8, Bools, text case, lists |
| [misuse-optional-as-value](misuse-optional-as-value.kav) | misuse | negative | the optional kept as an `Int` |
| n/a | fails | | min never fails while running |
| [recipes-cheapest-fare](recipes-cheapest-fare.kav) | recipes | positive | the cheapest fare |
| n/a | stages | | it has no `require` on a number and never fails itself, so values known while compiling give nothing different from values worked out while running (1.8, 7.7) |
| [conformance: list-min-max-of-text-chars-and-tuples](../../../conformance/14-standard-library/list-min-max-of-text-chars-and-tuples.kav) | types | positive | text, Chars, tuples, empty list |
| [conformance: sort-puts-nan-last](../../../conformance/14-standard-library/sort-puts-nan-last.kav) | edges | positive | `NaN` is not the smallest |
| [conformance: list-methods](../../../conformance/14-standard-library/list-methods.kav) | edges | positive | min of an empty list |
| [conformance: list-max-needs-items-with-an-order](../../../conformance/14-standard-library/list-max-needs-items-with-an-order.kav) | misuse | negative | a list of records |
