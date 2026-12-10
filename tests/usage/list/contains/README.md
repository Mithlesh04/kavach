# list.contains

`xs.contains(x: T) -> Bool` is `true` when an item equals `x`, compared as `==` compares ([2.2](../../../../docs/spec/02-types/02-collections.md), [1.8](../../../../docs/spec/01-basics/08-operators.md)).

| Case | Category | Check | About |
|---|---|---|---|
| [basic-on-the-list](basic-on-the-list.kav) | basic | positive | a guest is on the list, case matters |
| n/a | forms | | it has one form: the method call |
| n/a | layout | | made by the tool from the other cases |
| [inputs.cases.toml](inputs.cases.toml) | inputs | positive, 5 rows | literal, expression, own item, method result, text slice |
| [types.matrix.toml](types.matrix.toml) | types | positive, matrix | every built-in value type, empty, one and many items, and none equal |
| [nest-in-filter](nest-in-filter.kav) | nest | positive | inside a filter's lambda |
| [chain-after-map](chain-after-map.kav) | chain | positive | `map(…).contains(5)` |
| n/a | places | | a method call is an expression: nest and recipes show it in lambdas, loops and functions |
| [mix-with-features.cases.toml](mix-with-features.cases.toml) | mix | positive, 11 rows | a match guard, `none` among optionals, a `while` condition, an error function with `try`, a generic function, tuples of a module constant, optional fields of dict values, tasks, examples and a function value, a default argument in a test block, nested lists with `if let` |
| [edges.cases.toml](edges.cases.toml) | edges | positive, 10 rows | empty, empty text, Unicode, case, nested, tuple, none, largest UInt8 |
| [misuse-includes](misuse-includes.kav) | misuse | negative | `includes` names contains |
| [misuse-wrong-item-type](misuse-wrong-item-type.kav) | misuse | negative | text given to a list of numbers |
| n/a | fails | | it never fails while running |
| [recipes-hide-blocked-users](recipes-hide-blocked-users.kav) | recipes | positive | comments from blocked users left out |
| [recipes-check-a-shipping-country](recipes-check-a-shipping-country.kav) | recipes | positive | orders to countries on the shipping list |
| [recipes-take-attendance](recipes-take-attendance.kav) | recipes | positive | who of the roster is present, and who is absent |
| n/a | stages | | contains never fails, and gives the same answer at every stage |
| [conformance: list-reading-methods-on-empty-and-full-lists](../../../conformance/02-types/list-reading-methods-on-empty-and-full-lists.kav) | basic | positive | contains on lists |
| [misuse-types.cases.toml](misuse-types.cases.toml) | misuse | negative, 7 rows | a value of the wrong type for seven item types |
