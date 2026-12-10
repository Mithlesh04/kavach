# list.group_by

`items.group_by(key: fn(T) -> K) -> {K: [T]}` gives the items for each `key(item)`: keys in the order first seen, items in their order. Keys compare as dict keys do ([14.2](../../../../docs/spec/14-standard-library/02-built-in-methods.md#grouping-and-statistics)).

| Case | Category | Check | About |
|---|---|---|---|
| [basic-by-length](basic-by-length.kav) | basic | positive | names grouped by length |
| n/a | forms | | it has one form: the method call |
| n/a | layout | | made by the tool from the other cases |
| [inputs.cases.toml](inputs.cases.toml) | inputs | positive, 4 rows | `.field`, Int, Bool and tuple keys |
| [inputs-named-function](inputs-named-function.kav) | inputs | positive | a named function as the key |
| [types.matrix.toml](types.matrix.toml) | types | positive, matrix | every built-in value type but the floats (their `==` warns), empty, one and many items |
| [types-float.matrix.toml](types-float.matrix.toml) | types | warning, matrix | `Float` and `Float32`, whose `==` warns (1.8), empty, one and many items |
| [nest-group-in-group](nest-group-in-group.kav) | nest | positive | group_by inside map_values |
| [chain-then-keys](chain-then-keys.kav) | chain | positive | the keys, in the order first seen |
| n/a | places | | a method call is an expression: nest and recipes show it in lambdas, loops and functions |
| [mix-with-features.cases.toml](mix-with-features.cases.toml) | mix | positive, 10 rows | groups matched by size in a `for`, a key from an optional field, groups read through `?.`, a tuple key in an error function, a generic bound, a task, a method, an example, union items by a named function, a test block |
| [edges.cases.toml](edges.cases.toml) | edges | positive, 6 rows | one, one key, own keys, Unicode, optional keys, Int8 limits |
| [misuse-index-by-position](misuse-index-by-position.kav) | misuse | negative | the result read as a list |
| [recipes-orders-per-customer](recipes-orders-per-customer.kav) | recipes | positive | orders counted per customer |
| [recipes-total-per-region](recipes-total-per-region.kav) | recipes | positive | sales grouped per region, each group's amounts added with `map_values` |
| [recipes-top-scorer-per-class](recipes-top-scorer-per-class.kav) | recipes | positive | each class's size and top scorer |
| n/a | stages | | the spec checks none of its values while compiling (1.8 covers operators, indexes and `unwrap`, not this method), so a literal list and one worked out while running give the same result in every stage |
| [conformance: group-by-keeps-the-order-first-seen](../../../conformance/14-standard-library/group-by-keeps-the-order-first-seen.kav) | edges | positive | order, and an empty list |
| [conformance: group-by-keys-compare-as-dict-keys](../../../conformance/14-standard-library/group-by-keys-compare-as-dict-keys.kav) | edges | positive | `0.0` and `-0.0`, tuple keys |
| [conformance: grouping-keys-are-checked](../../../conformance/14-standard-library/grouping-keys-are-checked.kav) | misuse | negative | a misspelled field |
| [conformance: a-sum-per-key-is-one-pass](../../../conformance/14-standard-library/a-sum-per-key-is-one-pass.kav) | chain | positive | `group_by(key).map_values(g => g.sum(f))` |
| [conformance: a-sum-per-key-overflows-as-sum-does](../../../conformance/14-standard-library/a-sum-per-key-overflows-as-sum-does.kav) | fails | failure | a sum per key past `Int` |
| [conformance: sum-by-names-group-by-and-sum](../../../conformance/14-standard-library/sum-by-names-group-by-and-sum.kav) | misuse | negative | `sum_by` names this form |
