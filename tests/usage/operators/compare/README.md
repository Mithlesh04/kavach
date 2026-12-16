# operator.compare

`== != < <= > >=`. Equality compares contents at every depth; order is defined for numbers, text, characters, `Bool`, tuples and lists of them, and `Comparable` types. Comparisons chain: `0 <= i < n`.

Spec: [1.8 Operators](../../../../docs/spec/01-basics/08-operators.md). Usage cases written from the spec; the rules themselves are checked in [tests/conformance/01-basics](../../../conformance/01-basics/).

| Case | Category | Check | About |
|---|---|---|---|
| [basic-within-budget](basic-within-budget.kav) | basic | positive | `<=` and `==` compare two numbers and give a Bool. |
| [forms.cases.toml](forms.cases.toml) | forms | positive, 12 rows | `!=` and `not ==`, `<` and `>` turned round, `<=` and `not >`, a chain and its `and`, `compare`, a `T: Comparable` bound, an own type's operator and method |
| [layout.cases.toml](layout.cases.toml) | layout | positive, 8 rows | broken after `==` and `!=`, `<` and `>` broken inside parentheses, a chain over lines, a condition over lines, no spaces, a block comment between |
| [layout-breaks.cases.toml](layout-breaks.cases.toml) | layout | negative, 3 rows | a line that ends with `<` or `>`, or starts with `==`, ends the statement (1.1) |
| [layout-line-end.matrix.toml](layout-line-end.matrix.toml) | layout | positive, matrix | every type of values.toml × `== != <= >=` × 4 breaks (after the operator, after it with a comment, before it inside parentheses, a chain broken after each), pairwise |
| [layout-line-end-refused.matrix.toml](layout-line-end-refused.matrix.toml) | layout | negative, matrix | every type of values.toml × a line that ends with `<` or `>`, pairwise |
| [inputs.matrix.toml](inputs.matrix.toml) | inputs | positive; matrix, pairwise | `== != < <= > >=` × the left side from a literal, const, let, call, field, item, arithmetic, `??`, `if` × the right side from a literal, const, let, call, field, item, arithmetic, method |
| [types-equality-deep](types-equality-deep.kav) | types | positive | `==` and `!=` compare records, optionals and nested lists by their contents. |
| [types-own-comparable-chain](types-own-comparable-chain.kav) | types | positive | A Comparable type's `<` and `<=` work in a chain, each through its compare. |
| [types-generic-type-compares-plain-values](types-generic-type-compares-plain-values.kav) | types | positive | A generic type whose method compares its `T` with `==` works for any `T` that holds no function. |
| [types.cases.toml](types.cases.toml) | types | positive, 13 rows | `<`, `==`, `>=` on each type with an order |
| [nest.cases.toml](nest.cases.toml) | nest | positive, 7 rows | precedence, chains, ranges and bits beside comparisons |
| [chain.cases.toml](chain.cases.toml) | chain | positive, 5 rows | the Bool feeds `String(…)`, another comparison, a list's `count` |
| [places.matrix.toml](places.matrix.toml) | places | positive; matrix, pairwise | `== != < <= > >=` × a module constant, function, method, lambda, task, loop, match arm, match guard, `if` and `while` conditions, template, list item, default |
| [mix.cases.toml](mix.cases.toml) | mix | positive, 5 rows | `sort_by` a tuple, `filter` by a chain, a count in a `for` loop, `match` guards, `min` and `max` of text |
| [mix-types-in-places.matrix.toml](mix-types-in-places.matrix.toml) | mix | positive; matrix, pairwise | `== != < <= > >=` on Int, Int8, UInt64, `Int<bits: 12>`, a range number, Decimal, BigInt, String, Char, Bool, a tuple, a list and Bytes × an if condition, template, argument, `return`, typed lambda, match guard |
| [mix-floats-in-places.matrix.toml](mix-floats-in-places.matrix.toml) | mix | positive; matrix, pairwise | `< <= > >=` on Float and Float32 × an if condition, template, argument, `return`, typed lambda, match guard |
| n/a | fails | | a comparison never fails while running: `==` takes every type that holds no function and order takes the types with one, both checked while compiling (1.8) |
| [edges.cases.toml](edges.cases.toml) | edges | positive, 6 rows | code-point order, shorter lists, Bool order, limits |
| [misuse-order-of-dicts](misuse-order-of-dicts.kav) | misuse | negative | A dict has no order, so comparing two dicts with `<` is refused; `==` works. |
| [misuse-order-of-optional](misuse-order-of-optional.kav) | misuse | negative | An optional has no order, so `<` on it is refused; give a default first. |
| [misuse-strict-not-equal](misuse-strict-not-equal.kav) | misuse | negative | `!==` is not Kavach: `!=` already compares values by their contents |
| [misuse-generic-type-given-a-function](misuse-generic-type-given-a-function.kav) | misuse | negative | A generic type whose method compares its `K` can't be made with a `K` holding a function. |
| [misuse-generic-type-written-in-a-parameter](misuse-generic-type-written-in-a-parameter.kav) | misuse | negative | The same type written with a `T` holding a function, in a parameter, is refused too. |
| [misuse-a-chain-of-masks](misuse-a-chain-of-masks.kav) | misuse | negative | A type's own `<` may give a list of Bools, and such a pair can't be in a chain: each pair is compared on its own. |
| [recipes-valid-port](recipes-valid-port.kav) | recipes | positive | A chained comparison checks that a port number is between 1 and 65535. |
| [recipes-sort-by-age-then-name](recipes-sort-by-age-then-name.kav) | recipes | positive | people sorted by age, then name |
| [recipes-is-a-version-newer](recipes-is-a-version-newer.kav) | recipes | positive | versions compared as lists |
| [stages-float-sum-worked-out-while-running](stages-float-sum-worked-out-while-running.kav) | stages | warning | `==` on a sum of float constants is exact and gives no warning; the same sum worked out while running differs in its last bits, so `==` warns and near is the right check. |

Functions can't be compared (1.8), already in the conformance tests: two functions (`functions-cant-be-compared`), values holding one (`values-holding-functions-cant-be-compared`), a generic function's `T` (`a-generic-compare-cant-take-a-function`), a generic type's `T` made, called statically and written (`a-generic-types-compare-cant-take-a-function`), and comparing with `none` (`a-function-may-be-compared-with-none`). `std.memo` alone compares functions as the same value: [std-memo](../../std-memo/README.md).
