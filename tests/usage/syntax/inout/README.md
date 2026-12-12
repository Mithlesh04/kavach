# inout

`fn bump(inout n: Int)` lets a function change the caller's variable. The argument is a place: a `let` variable, or a field or list item of one. The parameter's last value goes back to that place when the function returns, and nothing is shared while it runs. A function with `inout` parameters can't be a function value, so a lambda can't have one. Spec [3.9](../../../../docs/spec/03-functions.md#39-inout-parameters), [decision 0038](../../../../docs/decisions/0038-inout-parameters.md).

| Case | Category | Check | About |
|---|---|---|---|
| [basic-add-points](basic-add-points.kav) | basic | positive | an `inout` Int changed with `+=` |
| [forms-list-and-record](forms-list-and-record.kav) | forms | positive | an `inout` list grows, an `inout` record's field changes |
| [places.cases.toml](places.cases.toml) | places | positive, 6 rows | the call in a `for`, a `while`, an `if`, a `match` arm, on list items in a loop, in a method |
| [mix-while-loop](mix-while-loop.kav) | mix | positive | an `inout` number changed in a `while` loop, and a result |
| [fails-overflow-past-int8](fails-overflow-past-int8.kav) | fails | failure | `+= 1` on an `inout` Int8 at 127 panics |
| [misuse-loop-name-as-inout](misuse-loop-name-as-inout.kav) | misuse | negative | a `for` loop's name is not a place |
| [recipes-restock](recipes-restock.kav) | recipes | positive | the whole dict as `inout`, since an entry can't be |
| [stages-an-inout-call-hides-the-value](stages-an-inout-call-hides-the-value.kav) | stages | failure | after an `inout` call the compiler no longer knows the value, so the overflow is a panic while running |
| n/a | layout | | made by the tool from the cases above |
| [inputs.cases.toml](inputs.cases.toml) | inputs | positive, 7 rows | the place is a `let`, a field, a list item, a field of an item, an item of a nested list, an item at a worked-out index (worked out once), an `inout` parameter passed on |
| [types.matrix.toml](types.matrix.toml) | types | positive; matrix, pairwise | every type of values.toml set in a function, in a generic function, as a list item, and swapped |
| [nest.cases.toml](nest.cases.toml) | nest | positive, 5 rows | passed on in recursion, changed in a loop inside, called in a loop and `if`, two functions deep on a field, an item of an `inout` list |
| [chain.cases.toml](chain.cases.toml) | chain | positive, 3 rows | the function's result then `abs`, `??` and `upper`, and added to another `let` |
| [edges.cases.toml](edges.cases.toml) | edges | positive, 5 rows | a failed call keeps the old value, up to `UInt8`'s largest, an empty list grows, never changed, Unicode text |

Every built-in type as an `inout` parameter, in each form and each kind of place, is the matrix [fn/forms-declare-inout.matrix.toml](../fn/forms-declare-inout.matrix.toml). With a default: [named-arguments/mix-with-inout](../named-arguments/mix-with-inout.kav).

Already covered by the conformance tests, so not written again: [inout-changes-the-callers-variable](../../../conformance/03-functions/inout-changes-the-callers-variable.kav), [inout-needs-a-let](../../../conformance/03-functions/inout-needs-a-let.kav), [inout-takes-no-plain-value](../../../conformance/03-functions/inout-takes-no-plain-value.kav), [a-dict-entry-cant-be-inout](../../../conformance/03-functions/a-dict-entry-cant-be-inout.kav), [inout-variables-are-not-given-twice](../../../conformance/03-functions/inout-variables-are-not-given-twice.kav), [inout-passes-on-to-other-calls](../../../conformance/03-functions/inout-passes-on-to-other-calls.kav), [inout-keeps-the-old-value-on-failure](../../../conformance/03-functions/inout-keeps-the-old-value-on-failure.kav), [inout-is-a-copy-in-a-lambda](../../../conformance/03-functions/inout-is-a-copy-in-a-lambda.kav), [inout-functions-are-not-values](../../../conformance/03-functions/inout-functions-are-not-values.kav), [inout-through-an-interface](../../../conformance/03-functions/inout-through-an-interface.kav) and [an-inout-arguments-keys-are-worked-out-once](../../../conformance/03-functions/an-inout-arguments-keys-are-worked-out-once.kav).
