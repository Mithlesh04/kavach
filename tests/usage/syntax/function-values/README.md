# function-values

Functions are values: a named function or a lambda can be kept in a variable, a field, a list or a dict, passed and returned. A function type is written `fn(Int, Int) -> Int`, and says what its functions can fail with and may use: `fn(NewOrder) -> Order ! ApiError uses Db`. Only a function can be called. A function with `inout` parameters and a hook are not function values. Spec [3.4](../../../../docs/spec/03-functions.md#34-functions-are-values).

| Case | Category | Check | About |
|---|---|---|---|
| [basic-store-and-call](basic-store-and-call.kav) | basic | positive | a named function kept in a `const` and called |
| [forms.cases.toml](forms.cases.toml) | forms | positive, 8 rows | typed or worked out, a lambda, `!` in the type, `uses ()`, no result, a generic function made specific |
| [places.cases.toml](places.cases.toml) | places | positive, 9 rows | a field, a list, a dict, `map`'s argument, an argument, a module constant, a task, a function's result, a `match` arm |
| [mix-dict-of-operations](mix-dict-of-operations.kav) | mix | positive | a dict of functions walked with `for` |
| [misuse-call-result-instead-of-function](misuse-call-result-instead-of-function.kav) | misuse | negative | a call's result given where a function goes |
| [misuse-named-argument-through-a-value](misuse-named-argument-through-a-value.kav) | misuse | negative | a named argument through a function value is an `arguments` error |
| [recipes-price-pipeline](recipes-price-pipeline.kav) | recipes | positive | a list of steps run in order |
| n/a | layout | | made by the tool from the cases above |
| [stages-known-function-value-checked-while-running](stages-known-function-value-checked-while-running.kav) | stages | failure | a call through a known function value is checked only while running (7.7): it panics |
| [inputs.cases.toml](inputs.cases.toml) | inputs | positive, 11 rows | a function parameter given a named function, a lambda, dot shorthand, a `const`, a generic function, a type's function, a field, an item, a call's result, an opened optional, a parameter passed on |
| [types.matrix.toml](types.matrix.toml) | types | positive; matrix, pairwise | `fn(T) -> T`, `fn(T) -> T?`, `fn(T) -> T ! E` and `fn(Bool, T) -> T` over every type of values.toml |
| [nest.cases.toml](nest.cases.toml) | nest | positive, 6 rows | a function given to one that gives one, given back in, lists and dicts of them, an anonymous record, an optional in a list |
| [chain.cases.toml](chain.cases.toml) | chain | positive, 5 rows | called from a call then a method, in `map`, mapped then called, one result into the next, in a template |
| [edges.cases.toml](edges.cases.toml) | edges | positive, 9 rows | no parameters, no result, printed, `none`, an optional result, six parameters, an empty list, Unicode text, the same function twice |
| [fails-a-call-through-a-value-fails](fails-a-call-through-a-value-fails.kav) | fails | failure | the error of a call through a value ends `main` |
| [fails-a-panic-through-a-value](fails-a-panic-through-a-value.kav) | fails | failure | a division by zero inside a function called through a value |

Each built-in type through a function value is in [fn/forms-declare.matrix.toml](../fn/forms-declare.matrix.toml) (form `function value`).

Already covered by the conformance tests, so not written again: [functions-are-values](../../../conformance/03-functions/functions-are-values.kav), [function-values-are-passed-returned-and-stored](../../../conformance/03-functions/function-values-are-passed-returned-and-stored.kav), [function-types-say-their-errors](../../../conformance/03-functions/function-types-say-their-errors.kav), [a-function-must-fit-the-function-type](../../../conformance/03-functions/a-function-must-fit-the-function-type.kav), [a-function-that-can-fail-needs-a-type-that-says-so](../../../conformance/03-functions/a-function-that-can-fail-needs-a-type-that-says-so.kav), [a-failing-function-value-must-be-handled](../../../conformance/03-functions/a-failing-function-value-must-be-handled.kav), [only-functions-can-be-called](../../../conformance/03-functions/only-functions-can-be-called.kav), [function-fields-are-called](../../../conformance/03-functions/function-fields-are-called.kav), [a-dict-of-functions-has-one-type](../../../conformance/03-functions/a-dict-of-functions-has-one-type.kav), [functions-of-different-types-go-in-a-record-or-a-union](../../../conformance/03-functions/functions-of-different-types-go-in-a-record-or-a-union.kav), [uses-nothing-in-a-function-type](../../../conformance/03-functions/uses-nothing-in-a-function-type.kav) and [generic-functions-are-values](../../../conformance/03-functions/generic-functions-are-values.kav).
