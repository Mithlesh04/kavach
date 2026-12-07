# operator.logic

`and`, `or` and `not`, written as words, on `Bool`s. `not` binds tighter than the comparisons, then `and`, then `or`.

Spec: [1.8 Operators](../../../../docs/spec/01-basics/08-operators.md). Usage cases written from the spec; the rules themselves are checked in [tests/conformance/01-basics](../../../conformance/01-basics/).

| Case | Category | Check | About |
|---|---|---|---|
| [basic-can-ship](basic-can-ship.kav) | basic | positive | `and`, `or` and `not` join Bool values in words. |
| [basic-truth-table.cases.toml](basic-truth-table.cases.toml) | basic | positive, 8 rows | `and` and `or` on every pair of Bools |
| [types.cases.toml](types.cases.toml) | types | positive, 6 rows | Bools from comparisons, methods, `none` tests and `is` |
| [nest.cases.toml](nest.cases.toml) | nest | positive, 5 rows | precedence of `not`, `and`, `or` |
| [edges.cases.toml](edges.cases.toml) | edges | positive, 4 rows | long chains, Bools compared |
| [misuse-double-ampersand](misuse-double-ampersand.kav) | misuse | negative | `&&` is not Kavach: logic is written in words. |
| [misuse-not-before-compare](misuse-not-before-compare.kav) | misuse | negative | `not` binds tighter than `>`, so `not count > 5` applies `not` to an Int; put the comparison in parentheses. |
| [recipes-free-shipping](recipes-free-shipping.kav) | recipes | positive | An order ships free when it is large or the buyer is a member, and it isn't going far away. |
| n/a | stages | | `and`, `or` and `not` have no rule that changes with the stage; a condition that tests a known let is in [syntax/if](../../syntax/if/README.md) |
