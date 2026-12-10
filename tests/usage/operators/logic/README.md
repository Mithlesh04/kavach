# operator.logic

`and`, `or` and `not`, written as words, on `Bool`s. `not` binds tighter than the comparisons, then `and`, then `or`.

Spec: [1.8 Operators](../../../../docs/spec/01-basics/08-operators.md). Usage cases written from the spec; the rules themselves are checked in [tests/conformance/01-basics](../../../conformance/01-basics/).

| Case | Category | Check | About |
|---|---|---|---|
| [basic-can-ship](basic-can-ship.kav) | basic | positive | `and`, `or` and `not` join Bool values in words. |
| [basic-truth-table.cases.toml](basic-truth-table.cases.toml) | basic | positive, 8 rows | `and` and `or` on every pair of Bools |
| [forms.cases.toml](forms.cases.toml) | forms | positive, 11 rows | each word and the `if` or comparison it stands for, and De Morgan's two pairs |
| [layout.cases.toml](layout.cases.toml) | layout | positive, 5 rows | broken after `and` and `or`, a condition over three lines, `and` starting a line inside parentheses, a block comment between |
| [layout-breaks.cases.toml](layout-breaks.cases.toml) | layout | negative, 2 rows | a line that starts with `and` or `or` ends the statement before it (1.1) |
| [layout-not-ends-a-line](layout-not-ends-a-line.kav) | layout | positive | a line that ends with `not`, alone or after `and`, continues |
| [inputs.matrix.toml](inputs.matrix.toml) | inputs | positive; matrix, pairwise | `and`, `or` × the left side from a literal, const, let, call, field, item, comparison, `??`, method, `not` × the right side from a literal, const, let, call, field, item, comparison, method, group |
| [types.cases.toml](types.cases.toml) | types | positive, 6 rows | Bools from comparisons, methods, `none` tests and `is` |
| [nest.cases.toml](nest.cases.toml) | nest | positive, 5 rows | precedence of `not`, `and`, `or` |
| [chain.cases.toml](chain.cases.toml) | chain | positive, 5 rows | the Bool feeds `String(…)`, a comparison, a list's `count` and `all` |
| [places.matrix.toml](places.matrix.toml) | places | positive; matrix, pairwise | `and`, `or` × a module constant, function, method, lambda, task, loop, match guard, `if` and `while` conditions, template, list item, default, a function with `require` |
| [mix.cases.toml](mix.cases.toml) | mix | positive, 5 rows | `filter`, `any`, a `for` loop over pairs, `is` narrowing through `and`, a short circuit that guards an index |
| [mix-precedence.cases.toml](mix-precedence.cases.toml) | mix | positive, 12 rows | `not` before `==` and after `.`, `and` before `or`, a chain, arithmetic and `??` before the words, and which side runs |
| [mix-features.cases.toml](mix-features.cases.toml) | mix | positive, 13 rows | `try` and `catch`, match guards over a dict, a record's method, `while` with `break`, a closure, a tuple, a variant's field, a set, a frozen list, a `Shared`, tasks, an `if` as a value |
| [mix-types-and-places.matrix.toml](mix-types-and-places.matrix.toml) | mix | positive; matrix, pairwise | `and`, `or`, `not` on comparisons of every type in values.toml × an if and a while condition, template, argument, a function's result, lambda, match guard, assignment |
| [fails.cases.toml](fails.cases.toml) | fails | failure, 2 rows | the left side doesn't decide, so the right side runs and its index panics |
| [edges.cases.toml](edges.cases.toml) | edges | positive, 4 rows | long chains, Bools compared |
| [misuse-double-ampersand](misuse-double-ampersand.kav) | misuse | negative | `&&` is not Kavach: logic is written in words. |
| [misuse-not-before-compare](misuse-not-before-compare.kav) | misuse | negative | `not` binds tighter than `>`, so `not count > 5` applies `not` to an Int; put the comparison in parentheses. |
| [misuse-precedence.cases.toml](misuse-precedence.cases.toml) | misuse | negative, 5 rows | `not` before `is`, `?.` and `??`, and an Int or an optional given to `and` or `or` |
| [recipes-free-shipping](recipes-free-shipping.kav) | recipes | positive | An order ships free when it is large or the buyer is a member, and it isn't going far away. |
| [recipes-check-for-a-header-row](recipes-check-for-a-header-row.kav) | recipes | positive | a header row, an empty file never read |
| [recipes-validate-a-signup-form](recipes-validate-a-signup-form.kav) | recipes | positive | a signup form checked |
| n/a | stages | | `and`, `or` and `not` have no rule that changes with the stage; a condition that tests a known let is in [syntax/if](../../syntax/if/README.md) |
