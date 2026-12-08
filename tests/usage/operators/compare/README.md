# operator.compare

`== != < <= > >=`. Equality compares contents at every depth; order is defined for numbers, text, characters, `Bool`, tuples and lists of them, and `Comparable` types. Comparisons chain: `0 <= i < n`.

Spec: [1.8 Operators](../../../../docs/spec/01-basics/08-operators.md). Usage cases written from the spec; the rules themselves are checked in [tests/conformance/01-basics](../../../conformance/01-basics/).

| Case | Category | Check | About |
|---|---|---|---|
| [basic-within-budget](basic-within-budget.kav) | basic | positive | `<=` and `==` compare two numbers and give a Bool. |
| [types-equality-deep](types-equality-deep.kav) | types | positive | `==` and `!=` compare records, optionals and nested lists by their contents. |
| [types-own-comparable-chain](types-own-comparable-chain.kav) | types | positive | A Comparable type's `<` and `<=` work in a chain, each through its compare. |
| [types.cases.toml](types.cases.toml) | types | positive, 13 rows | `<`, `==`, `>=` on each type with an order |
| [nest.cases.toml](nest.cases.toml) | nest | positive, 7 rows | precedence, chains, ranges and bits beside comparisons |
| [edges.cases.toml](edges.cases.toml) | edges | positive, 6 rows | code-point order, shorter lists, Bool order, limits |
| [misuse-order-of-dicts](misuse-order-of-dicts.kav) | misuse | negative | A dict has no order, so comparing two dicts with `<` is refused; `==` works. |
| [misuse-order-of-optional](misuse-order-of-optional.kav) | misuse | negative | An optional has no order, so `<` on it is refused; give a default first. |
| [misuse-strict-not-equal](misuse-strict-not-equal.kav) | misuse | negative | `!==` is not Kavach: `!=` already compares values by their contents |
| [recipes-valid-port](recipes-valid-port.kav) | recipes | positive | A chained comparison checks that a port number is between 1 and 65535. |
| [stages-float-sum-worked-out-while-running](stages-float-sum-worked-out-while-running.kav) | stages | warning | `==` on a sum of float constants is exact and gives no warning; the same sum worked out while running differs in its last bits, so `==` warns and near is the right check. |
