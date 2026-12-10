# without

`R without a, b` is the record `R` with every field but `a` and `b`, as an anonymous record; `U without A` is a union without the member or variant `A`. `r.without(a, b)` makes such a value from a record. See spec [2.24](../../../../docs/spec/02-types/24-types-made-from-types.md).

| Case | Category | Check | About |
|---|---|---|---|
| [basic-leave-out-a-secret](basic-leave-out-a-secret.kav) | basic | positive | `u.without(password)` printed |
| [forms-type-alias](forms-type-alias.kav) | forms | positive | An alias, and a function that makes one |
| [forms-several-names-in-a-literal](forms-several-names-in-a-literal.kav) | forms | positive | Two names, and a literal of the type |
| [forms-in-a-parameter-list](forms-in-a-parameter-list.kav) | forms | positive | In parentheses in a parameter list |
| [forms-inline-union-member](forms-inline-union-member.kav) | forms | positive | A member left out of an inline union |
| [forms-declared-union-variants](forms-declared-union-variants.kav) | forms | positive | A variant left out of a declared union |
| n/a | layout | | Made by the tool from the other cases |
| n/a | inputs | | It takes field names, never values |
| [types-narrowed-by-is-else](types-narrowed-by-is-else.kav) | types | positive | After `if e is DbError.NotFound`, `else` holds a `DbError without NotFound`; records, inline unions and generic records are in the forms and places cases |
| [nest-in-a-template](nest-in-a-template.kav) | nest | positive | Filled into a template |
| [chain-then-read-a-field](chain-then-read-a-field.kav) | chain | positive | A field read, then a method |
| [places-list-item-type](places-list-item-type.kav) | places | positive | A list's item type |
| [places-generic-function](places-generic-function.kav) | places | positive | Inside a generic function |
| [mix-frozen-gives-a-plain-value](mix-frozen-gives-a-plain-value.kav) | mix | positive | On a frozen value |
| [mix-with-features.cases.toml](mix-with-features.cases.toml) | mix | positive, 10 rows | After `map` in a `for`, a parameter in a match guard, an optional result, dict values, a task, an error function, then `with`, a module constant, compared in an `if`, a list a function gives |
| [edges-keeps-one-field](edges-keeps-one-field.kav) | edges | positive | Every field but one left out |
| [misuse-field-it-lacks](misuse-field-it-lacks.kav) | misuse | negative | A name that isn't a field |
| [misuse-whole-record-given](misuse-whole-record-given.kav) | misuse | negative | A whole record where the smaller type goes |
| [misuse-typescript-omit](misuse-typescript-omit.kav) | misuse | negative | `Omit<…>` |
| [misuse-leaves-no-field](misuse-leaves-no-field.kav) | misuse | negative | Every field left out |
| [misuse-arm-for-a-left-out-variant](misuse-arm-for-a-left-out-variant.kav) | misuse | negative | A `match` arm for a variant left out |
| n/a | fails | | Worked out when compiling: nothing fails while running |
| [recipes-users-as-json](recipes-users-as-json.kav) | recipes | positive | Users written as JSON without passwords |
| [recipes-hide-cost-in-a-response](recipes-hide-cost-in-a-response.kav) | recipes | positive | orders sent out without their cost price |
| [recipes-compare-ignoring-timestamps](recipes-compare-ignoring-timestamps.kav) | recipes | positive | two versions compared without their timestamps |
| n/a | stages | | Worked out when compiling from types and field names: no value can change the result at any stage |
