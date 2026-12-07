# provide

`provide Name = value { … }` gives a value to all the code its block runs, however deep in its calls. A function reads it with `Name.current()`, which gives a `Name?`: `none` when nothing provides one. `Name` is a record, union or distinct type the program declares. The value ends with its block, and a task keeps the values provided where it was spawned. Spec [3.12](../../../../docs/spec/03-functions.md#312-provided-values), [decision 0162](../../../../docs/decisions/0162-provided-values.md).

| Case | Category | Check | About |
|---|---|---|---|
| [basic-locale-for-a-greeting](basic-locale-for-a-greeting.kav) | basic | positive | a distinct type provided around one call, and the default outside |
| [forms-union-value](forms-union-value.kav) | forms | positive | a union provided, read with `match` |
| [places.cases.toml](places.cases.toml) | places | positive, 6 rows | the block in an `if`, a loop, a `match` arm, a helper; read by a lambda and a method called inside |
| [mix-optional-field](mix-optional-field.kav) | mix | positive | `current()?.field ?? default` |
| [misuse-current-with-an-argument](misuse-current-with-an-argument.kav) | misuse | negative | `current` takes no arguments |
| [recipes-request-id-in-logs](recipes-request-id-in-logs.kav) | recipes | positive | a request id in every log line |
| [stages-test-calls-without-the-provided-value](stages-test-calls-without-the-provided-value.kav) | stages | positive; failure under test | `main` provides the value; `kavach test` calls the function alone, where `current()` gives `none` |
| n/a | layout | | made by the tool from the cases above |

Not written, as the spec leaves them open (chapter 3, Open questions): a type with type parameters, a type named through its module, and agents started inside a `provide` block.

Already covered by the conformance tests, so not written again: [provide-gives-a-value-to-the-calls-in-its-block](../../../conformance/03-functions/provide-gives-a-value-to-the-calls-in-its-block.kav), [a-provided-value-ends-with-its-block](../../../conformance/03-functions/a-provided-value-ends-with-its-block.kav), [a-provided-value-has-its-types-type](../../../conformance/03-functions/a-provided-value-has-its-types-type.kav), [only-a-programs-own-type-can-be-provided](../../../conformance/03-functions/only-a-programs-own-type-can-be-provided.kav), [current-gives-none-when-nothing-provides](../../../conformance/03-functions/current-gives-none-when-nothing-provides.kav), [current-must-be-checked-for-none](../../../conformance/03-functions/current-must-be-checked-for-none.kav), [an-inner-provide-hides-the-outer-one](../../../conformance/03-functions/an-inner-provide-hides-the-outer-one.kav), [a-lambda-reads-what-is-provided-where-it-is-called](../../../conformance/03-functions/a-lambda-reads-what-is-provided-where-it-is-called.kav), [a-spawned-task-keeps-the-provided-values](../../../conformance/03-functions/a-spawned-task-keeps-the-provided-values.kav) and [two-tasks-keep-their-own-provided-values](../../../conformance/03-functions/two-tasks-keep-their-own-provided-values.kav).
