# operator.is

`x is T` gives a `Bool`: whether `x` holds a `T`, for an inline union, a declared union's variant, an interface value or an `Unknown`. Inside `if x is T`, `x` is a `T`.

Spec: [2.15 Interface values](../../../../docs/spec/02-types/15-interface-values.md). Usage cases written from the spec; the rules themselves are checked in [tests/conformance/02-types](../../../conformance/02-types/).

| Case | Category | Check | About |
|---|---|---|---|
| [basic-count-numbers](basic-count-numbers.kav) | basic | positive | `x is T` checks which member of an inline union a value holds, and inside the if the value is that type. |
| [forms.cases.toml](forms.cases.toml) | forms | positive, 7 rows | `is` in an `if` and the `match` by type it stands for, `not (x is T)`, a variant and its `match`, an interface value and its `match` |
| [layout.cases.toml](layout.cases.toml) | layout | positive, 4 rows | broken before `is` and before the type inside parentheses, a block comment between, in parentheses |
| n/a | layout | | a line that ends with `is` outside parentheses: 1.1 continues a line that ends with an operator, and `is` is listed with the comparisons (1.8) but is a keyword only between a value and a type (1.6): an open question |
| [inputs.cases.toml](inputs.cases.toml) | inputs | positive, 6 rows | the value from a parameter, a call, list items, record fields, a `for` loop's name, a lambda's parameter |
| [types-interface-value](types-interface-value.kav) | types | positive | `is` checks which type an interface value holds, and narrows it to read that type's fields. |
| [types-variant-in-filter](types-variant-in-filter.kav) | types | positive | `is` checks a declared union's variant, and gives a Bool a lambda can return. |
| [nest-not-in-parentheses](nest-not-in-parentheses.kav) | nest | positive | `not (x is T)` turns the check around; with parentheses the meaning is plain. |
| [chain.cases.toml](chain.cases.toml) | chain | positive, 4 rows | the Bool feeds `String(…)`, `count`, a comparison; `filter` then `len` |
| [places.cases.toml](places.cases.toml) | places | positive, 9 rows | a module constant, method, lambda, task, match guard, `while` condition, a condition joined by `and`, `require`, template |
| [mix.cases.toml](mix.cases.toml) | mix | positive, 4 rows | a sum in a `for` loop, `else` narrowing to the rest, `and` narrowing, `filter` |
| [mix-types-and-places.matrix.toml](mix-types-and-places.matrix.toml) | mix | positive; matrix, pairwise | every type in values.toml as a member beside a record × an if that narrows, an else that narrows, `and`, `or`, a match guard, a template, a function's result, an argument, a lambda, a while condition |
| [mix-precedence.cases.toml](mix-precedence.cases.toml) | mix | positive, 8 rows | `is` against `or`, `and`, `not`, `+`, `==`, and two members in one check |
| [mix-features.cases.toml](mix-features.cases.toml) | mix | positive, 9 rows | `fail` and `try` in a function that can fail, match guards over a dict, a record method, a closure, a tuple taken apart, a variant's payload, a frozen list, `for` with `break`, tasks |
| [mix-contracts-and-tests](mix-contracts-and-tests.kav) | mix | positive | A function that splits on `is` keeps its ensure for every generated value, and its example lines and test block pass. |
| n/a | fails | | `is` only reads which type a value holds (2.15): it never fails while running |
| [edges-last-member-in-else](edges-last-member-in-else.kav) | edges | positive | After `is` has ruled out two members of a three-member union, the last else has the one left. |
| [misuse-member-method-outside](misuse-member-method-outside.kav) | misuse | negative | The narrowing from `is` holds only inside the if: outside it the value is the whole union again. |
| [recipes-split-a-row](recipes-split-a-row.kav) | recipes | positive | A row of mixed cells is split with `is`: numbers are added up and the else branch keeps the text. |
| [recipes-area-of-each-shape](recipes-area-of-each-shape.kav) | recipes | positive | each shape's area by its type |
| [recipes-count-clicks-among-events](recipes-count-clicks-among-events.kav) | recipes | positive | clicks told from other events |
| [stages-known-type-warns](stages-known-type-warns.kav) | stages | warning | `is` on a value whose type the compiler knows is always true and warns; on an interface value it is checked while running. |
