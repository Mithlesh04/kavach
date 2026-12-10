# set.any

`s.any(test: fn(T) -> Bool) -> Bool` says whether at least one value passes `test`, going through the values in insertion order, as for a list ([14.2](../../../../docs/spec/14-standard-library/02-built-in-methods.md)). An empty set gives `false`.

| Case | Category | Check | About |
|---|---|---|---|
| [basic-any-urgent](basic-any-urgent.kav) | basic | positive | one tag passes |
| n/a | forms | | it has one form: the method call |
| n/a | layout | | made by the tool from the other cases |
| [inputs.cases.toml](inputs.cases.toml) | inputs | positive, 4 rows | named function, lambdas, a block lambda |
| [types.matrix.toml](types.matrix.toml) | types | positive, matrix | every built-in value type but the floats, whose `==` with 2.5 warns (1.8); the sample alone, with another, and missing |
| [types-float.matrix.toml](types-float.matrix.toml) | types | warning, matrix | `Float` and `Float32`, whose `==` with 2.5 warns (1.8); the sample alone, with another, and missing |
| [nest-in-filter](nest-in-filter.kav) | nest | positive | inside a list's filter |
| n/a | chain | | it gives a `Bool`, which has no methods to chain |
| n/a | places | | a method call is an expression: nest and recipes show it in lambdas, loops and functions |
| [mix-optional-values-in-a-record-field.cases.toml](mix-optional-values-in-a-record-field.cases.toml) | mix | positive, 5 rows | optional values in a record's field, `??` in a lambda over a local |
| [edges.cases.toml](edges.cases.toml) | edges | positive, 5 rows | empty, one, none, Unicode, lists |
| [misuse-some](misuse-some.kav) | misuse | negative | `some` names `any` |
| n/a | fails | | it fails only where its lambda does |
| [recipes-allergy-check](recipes-allergy-check.kav) | recipes | positive | a dish checked for allergies |
| [recipes-flag-risky-logins](recipes-flag-risky-logins.kav) | recipes | positive | users who logged in from a blocked country |
| [recipes-vegetarian-dishes](recipes-vegetarian-dishes.kav) | recipes | positive | dishes with no meat in them |
| n/a | stages | | the spec checks none of its values while compiling (1.8 covers operators, indexes and `unwrap`, not this method), so values known while compiling and values worked out while running give the same result in every stage |
| [conformance: sets-walk-like-lists](../../../conformance/14-standard-library/sets-walk-like-lists.kav) | basic | positive | any on numbers, text, tuples and an empty set |
