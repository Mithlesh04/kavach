# only

`R only a, b` is the record `R` with only the fields `a` and `b`, as an anonymous record; `U only A` keeps only the member or variant `A` of a union. `r.only(a, b)` makes such a value from a record. See spec [2.24](../../../../docs/spec/02-types/24-types-made-from-types.md).

| Case | Category | Check | About |
|---|---|---|---|
| [basic-keep-two-fields](basic-keep-two-fields.kav) | basic | positive | `u.only(id, name)` printed |
| [forms-type-keeps-a-secret](forms-type-keeps-a-secret.kav) | forms | positive | A kept `secret` field stays secret |
| [forms-one-union-member-left](forms-one-union-member-left.kav) | forms | positive | One member left is that type |
| [forms-default-stays](forms-default-stays.kav) | forms | positive | A kept default may be left out |
| n/a | layout | | Made by the tool from the other cases |
| n/a | inputs | | It takes field names, never values |
| [types-declared-union-variant](types-declared-union-variant.kav) | types | positive | One variant kept is still a `DbError` |
| [types-narrowed-by-is](types-narrowed-by-is.kav) | types | positive | Inside `if e is DbError.NotFound`, `e` is a `DbError only NotFound` |
| n/a | nest | | Inside `==` and `print` in mix-compares-with-a-literal |
| [chain-then-with](chain-then-with.kav) | chain | positive | The result copied with `with` |
| [places-in-a-map](places-in-a-map.kav) | places | positive | In a lambda given to `map` |
| [mix-compares-with-a-literal](mix-compares-with-a-literal.kav) | mix | positive | `==` with a written-out anonymous record |
| [mix-with-features.cases.toml](mix-with-features.cases.toml) | mix | positive, 9 rows | Taken apart, dict values, a kept optional field with `??`, a function that fails, a task, a generic record with a bound, a match guard, a test block, a template in a loop |
| [edges-kept-field-may-be-left-out](edges-kept-field-may-be-left-out.kav) | edges | positive | A kept `nick?` field left out of a literal |
| [misuse-name-written-twice](misuse-name-written-twice.kav) | misuse | negative | A name written twice |
| [misuse-a-type-parameter](misuse-a-type-parameter.kav) | misuse | negative | `T only name` on a type parameter |
| n/a | fails | | Worked out when compiling: nothing fails while running |
| [recipes-leaderboard](recipes-leaderboard.kav) | recipes | positive | Top players with only name and score |
| [recipes-public-directory](recipes-public-directory.kav) | recipes | positive | only the name and city of active users |
| [recipes-shipping-labels](recipes-shipping-labels.kav) | recipes | positive | a label type made of a customer's address fields |
| n/a | stages | | Worked out when compiling from types and field names: no value can change the result at any stage |
