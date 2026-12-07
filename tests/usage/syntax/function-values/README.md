# function-values

Functions are values: a named function or a lambda can be kept in a variable, a field, a list or a dict, passed and returned. A function type is written `fn(Int, Int) -> Int`, and says what its functions can fail with and may use: `fn(NewOrder) -> Order ! ApiError uses Db`. Only a function can be called. A function with `inout` parameters and a hook are not function values. Spec [3.4](../../../../docs/spec/03-functions.md#34-functions-are-values).

| Case | Category | Check | About |
|---|---|---|---|
| [basic-store-and-call](basic-store-and-call.kav) | basic | positive | a named function kept in a `const` and called |
| [forms.cases.toml](forms.cases.toml) | forms | positive, 8 rows | typed or worked out, a lambda, `!` in the type, `uses ()`, no result, a generic function made specific |
| [places.cases.toml](places.cases.toml) | places | positive, 9 rows | a field, a list, a dict, `map`'s argument, an argument, a module constant, a task, a function's result, a `match` arm |
| [mix-dict-of-operations](mix-dict-of-operations.kav) | mix | positive | a dict of functions walked with `for` |
| [misuse-call-result-instead-of-function](misuse-call-result-instead-of-function.kav) | misuse | negative | a call's result given where a function goes |
| [recipes-price-pipeline](recipes-price-pipeline.kav) | recipes | positive | a list of steps run in order |
| n/a | layout | | made by the tool from the cases above |
| n/a | stages | | whether 7.7 sees a call through a function value whose function is known (`const f = half`, then `f(-4)`) is an open question of chapter 7; nothing else about a function value changes with the stage |

Each built-in type through a function value is in [fn/forms-declare.matrix.toml](../fn/forms-declare.matrix.toml) (form `function value`).

Already covered by the conformance tests, so not written again: [functions-are-values](../../../conformance/03-functions/functions-are-values.kav), [function-values-are-passed-returned-and-stored](../../../conformance/03-functions/function-values-are-passed-returned-and-stored.kav), [function-types-say-their-errors](../../../conformance/03-functions/function-types-say-their-errors.kav), [a-function-must-fit-the-function-type](../../../conformance/03-functions/a-function-must-fit-the-function-type.kav), [a-function-that-can-fail-needs-a-type-that-says-so](../../../conformance/03-functions/a-function-that-can-fail-needs-a-type-that-says-so.kav), [a-failing-function-value-must-be-handled](../../../conformance/03-functions/a-failing-function-value-must-be-handled.kav), [only-functions-can-be-called](../../../conformance/03-functions/only-functions-can-be-called.kav), [function-fields-are-called](../../../conformance/03-functions/function-fields-are-called.kav), [a-dict-of-functions-has-one-type](../../../conformance/03-functions/a-dict-of-functions-has-one-type.kav), [functions-of-different-types-go-in-a-record-or-a-union](../../../conformance/03-functions/functions-of-different-types-go-in-a-record-or-a-union.kav), [uses-nothing-in-a-function-type](../../../conformance/03-functions/uses-nothing-in-a-function-type.kav) and [generic-functions-are-values](../../../conformance/03-functions/generic-functions-are-values.kav).
