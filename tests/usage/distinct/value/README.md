# distinct.value

`n.value` gives the value a distinct type holds, of the held type; through a `let` it can be changed (`n.value += 1`). See spec [2.21](../../../../docs/spec/02-types/21-distinct-types.md).

| Case | Category | Check | About |
|---|---|---|---|
| [basic-read-the-value](basic-read-the-value.kav) | basic | positive | Read and used in arithmetic |
| n/a | forms | | `.value` has one spelling; changing it through a `let` is in edges-changed-through-let |
| n/a | layout | | Made by the tool from the other cases |
| [inputs.cases.toml](inputs.cases.toml) | inputs | positive, 4 rows | From a made value, a call, a list item, a dict key |
| [types.cases.toml](types.cases.toml) | types | positive, one row per built-in type | It is of the held type |
| [nest-in-a-new-one](nest-in-a-new-one.kav) | nest | positive | Inside another distinct value |
| [chain-text-methods](chain-text-methods.kav) | chain | positive | Text methods after it |
| [places-in-a-lambda](places-in-a-lambda.kav) | places | positive | Inside a lambda given to `map` |
| [mix-match-on-the-value](mix-match-on-the-value.kav) | mix | positive | A `match` on the number it holds |
| [edges.cases.toml](edges.cases.toml) | edges | positive, 4 rows | Empty text, through `?.`, `none`, Unicode |
| [edges-changed-through-let](edges-changed-through-let.kav) | edges | positive | `+=` on it, and a new value |
| [misuse-change-a-const](misuse-change-a-const.kav) | misuse | negative | Changed on a `const` |
| n/a | fails | | Reading it never fails; one past the largest is in [../limits-past.cases.toml](../limits-past.cases.toml) |
| [recipes-total-per-customer](recipes-total-per-customer.kav) | recipes | positive | Orders totalled per customer id |
| [recipes-next-order-id](recipes-next-order-id.kav) | recipes | positive | typed ids read through value to make the next one |
| [recipes-money-in-paise](recipes-money-in-paise.kav) | recipes | positive | amounts in paise added through their value and shown in rupees |
| [conformance: distinct-types-hold-a-value](../../../conformance/02-types/distinct-types-hold-a-value.kav) | basic | conformance | Already a conformance test, linked, not copied |
| [stages-known-past-the-largest](stages-known-past-the-largest.kav) | stages | negative | Known values past the largest: refused while compiling |
| [stages-worked-out-past-the-largest](stages-worked-out-past-the-largest.kav) | stages | failure | The same worked out while running: a panic |
