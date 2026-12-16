# list.sum

`xs.sum(f: fn(T) -> N) -> N` adds `f` of every item, for any number type `N` (an `Int` for a smaller whole-number type). An empty list's sum is the zero of `N`: `0`, or `0.0` for a `Float`. Floats are added exactly and rounded once; the sum of whole numbers with limits is an `Int`, and a sum past the largest `Int` panics ([2.2](../../../../docs/spec/02-types/02-collections.md), [14.2](../../../../docs/spec/14-standard-library/02-built-in-methods.md#grouping-and-statistics)).

| Case | Category | Check | About |
|---|---|---|---|
| [basic-bill-total](basic-bill-total.kav) | basic | positive | add a bill |
| n/a | forms | | it has one form: the method call |
| n/a | layout | | made by the tool from the other cases |
| [inputs.cases.toml](inputs.cases.toml) | inputs | positive, 4 rows | named function, lambdas to Int and Float |
| [inputs-field-lambda](inputs-field-lambda.kav) | inputs | positive | `sum(.price)` |
| n/a | types | | the item types it takes are in edges and in the group's shapes matrix |
| [nest-average](nest-average.kav) | nest | positive | sum inside a division |
| [chain-after-filter](chain-after-filter.kav) | chain | positive | filter, then sum |
| n/a | places | | a method call is an expression: nest and recipes show it in lambdas, loops and functions |
| [mix-with-features.cases.toml](mix-with-features.cases.toml) | mix | positive, 11 rows | per key in `for`, optional fields with `??`, a lambda with `match`, a function that can fail under `try`, a `Number` bound, a range in `while` with `continue`, slices in tasks, a method with a default, an example, a test block, a frozen constant |
| [edges.cases.toml](edges.cases.toml) | edges | positive, 7 rows | empty Int and Float, one, cancelling, text lengths, nested, Int8 widened |
| [misuse-text-lambda](misuse-text-lambda.kav) | misuse | negative | a lambda giving text |
| [fails-overflow](fails-overflow.kav) | fails | failure | a sum past the largest Int panics |
| [recipes-cart-total](recipes-cart-total.kav) | recipes | positive | a cart's total |
| [recipes-split-shared-expenses](recipes-split-shared-expenses.kav) | recipes | positive | who owes and who gets back after a trip |
| [recipes-hours-worked-this-week](recipes-hours-worked-this-week.kav) | recipes | positive | the week's hours and the overtime past 40 |
| n/a | stages | | 1.8 makes known arithmetic that always overflows a compile error only for `+`, `-` and `*` written in the code; the spec says nothing of a known sum, so only the running panic is checked (fails-overflow) |
| [conformance: float-sums-are-exact-and-rounded-once](../../../conformance/14-standard-library/float-sums-are-exact-and-rounded-once.kav) | edges | positive | exact float sums |
| [conformance: an-empty-sum-is-zero-of-its-type](../../../conformance/02-types/an-empty-sum-is-zero-of-its-type.kav) | edges | positive | empty sums |
| [conformance: sum-by-names-group-by-and-sum](../../../conformance/14-standard-library/sum-by-names-group-by-and-sum.kav) | misuse | negative | `sum_by` is refused |
