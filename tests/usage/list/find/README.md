# list.find

`items.find(test: fn(T) -> Bool) -> T?` gives the first item `test` is true for, or `none` when there is none ([14.2](../../../../docs/spec/14-standard-library/02-built-in-methods.md)).

| Case | Category | Check | About |
|---|---|---|---|
| [basic-first-over](basic-first-over.kav) | basic | positive | the first price over 100 |
| n/a | forms | | it has one form: the method call |
| n/a | layout | | made by the tool from the other cases |
| [inputs.cases.toml](inputs.cases.toml) | inputs | positive, 4 rows | tests on numbers, text, two tests, no match |
| [inputs-named-function](inputs-named-function.kav) | inputs | positive | a named function in the test, a list from a call |
| [types.matrix.toml](types.matrix.toml) | types | positive, matrix | every built-in value type but the floats (their `==` warns), empty, one and many items, and none equal |
| [types-float.matrix.toml](types-float.matrix.toml) | types | warning, matrix | `Float` and `Float32`, whose `==` warns (1.8), empty, one and many items, and none equal |
| [nest-look-up-names](nest-look-up-names.kav) | nest | positive | find inside map |
| [chain-after-filter](chain-after-filter.kav) | chain | positive | filter, then find |
| n/a | places | | a method call is an expression: nest and recipes show it in lambdas, loops and functions |
| [mix-with-features.cases.toml](mix-with-features.cases.toml) | mix | positive, 10 rows | `match` with `none`, an optional field with `?.` and `??`, `if let` over a dict, `fail` in a match arm with `ok`/`err`, a generic bound, a closure in `while`, tasks, a method with a default, examples, union variants |
| [edges.cases.toml](edges.cases.toml) | edges | positive, 7 rows | empty, last, first, Bools, lists, largest Int, Unicode |
| [misuse-value-not-test](misuse-value-not-test.kav) | misuse | negative | a value instead of a test |
| n/a | fails | | find fails only where its test does |
| [recipes-look-up-a-user-by-email](recipes-look-up-a-user-by-email.kav) | recipes | positive | a user found by a typed email |
| [recipes-next-train](recipes-next-train.kav) | recipes | positive | the first train at or after a time |
| [recipes-first-free-room](recipes-first-free-room.kav) | recipes | positive | the first free room with enough beds |
| n/a | stages | | it has no `require` on a number and never fails itself, so values known while compiling give nothing different from values worked out while running (1.8, 7.7) |
| [conformance: find-and-index-of-give-none-when-missing](../../../conformance/14-standard-library/find-and-index-of-give-none-when-missing.kav) | edges | positive | no match, several matches, empty list |
| [conformance: list-methods](../../../conformance/14-standard-library/list-methods.kav) | basic | positive | find with `??` |
