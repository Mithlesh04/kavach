# dict.values

`d.values()` gives the dict's values, in the order their keys were first added ([2.2](../../../../docs/spec/02-types/02-collections.md)). It is a new collection with no limit, and equal values are all kept.

| Case | Category | Check | About |
|---|---|---|---|
| [basic-stock-counts](basic-stock-counts.kav) | basic | positive | values in insertion order |
| n/a | forms | | it has one form: the method call |
| n/a | layout | | made by the tool from the other cases |
| [inputs-call-result](inputs-call-result.kav) | inputs | positive | values of a function's result |
| [types.matrix.toml](types.matrix.toml) | types | positive, matrix | keys of every built-in value type; empty, one key and two |
| [nest-in-map](nest-in-map.kav) | nest | positive | inside a list's map lambda |
| [chain-sum](chain-sum.kav) | chain | positive | values, then sum |
| n/a | places | | a method call is an expression: nest and recipes show it in lambdas, loops and functions |
| [mix-sets-as-values.cases.toml](mix-sets-as-values.cases.toml) | mix | positive, 3 rows | a dict of sets built in a loop, its values' sizes |
| [edges.cases.toml](edges.cases.toml) | edges | positive, 6 rows | empty, one, equal values, none, lists, Unicode |
| [edges-no-limit](edges-no-limit.kav) | edges | positive | the values of a full dict can grow |
| [misuse-values-as-a-number](misuse-values-as-a-number.kav) | misuse | negative | stored as an `Int` |
| n/a | fails | | it never fails while running |
| [recipes-total-stock-value](recipes-total-stock-value.kav) | recipes | positive | the total and largest stock value |
| [recipes-budget-left](recipes-budget-left.kav) | recipes | positive | spending checked against each team's budget |
| [recipes-delivery-times](recipes-delivery-times.kav) | recipes | positive | fastest, middle and slowest delivery |
| n/a | stages | | the spec checks none of its values while compiling (1.8 covers operators, indexes and `unwrap`, not this method), so values known while compiling and values worked out while running give the same result in every stage |
| [conformance: map-methods-read-keys-and-values](../../../conformance/02-types/map-methods-read-keys-and-values.kav) | basic | positive | values in insertion order |
