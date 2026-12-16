# error-type

`! E` after a function's return type says which errors it can give. Error types are ordinary types; `! Error` takes any error, and `Error(message)` makes one from text. A call that can fail must be handled with `try`, `catch` or `match`. Spec [5.1](../../../../docs/spec/05-errors.md#51-declaring-errors), [5.4](../../../../docs/spec/05-errors.md#54-match-handle-each-case), [5.5](../../../../docs/spec/05-errors.md#55-the-error-catch-all).

| Case | Category | Check | About |
|---|---|---|---|
| [basic-declare-what-can-fail](basic-declare-what-can-fail.kav) | basic | positive | a function that says what it can fail with |
| [forms-full-signature-order](forms-full-signature-order.kav) | forms | positive | `! E` between the return type and the contracts |
| [forms-a-function-type-that-can-fail](forms-a-function-type-that-can-fail.kav) | forms | positive | a function value whose type says `! E` |
| [inputs.cases.toml](inputs.cases.toml) | inputs | positive, 8 rows | a union, a record, `Error` from text and from a template, `Error` holding a variant, `Int`, `String`, a union of two error types |
| [types.matrix.toml](types.matrix.toml) | types | positive; matrix, pairwise | every type of values.toml × a result, an optional result, no result, a function type, a generic function |
| [nest.cases.toml](nest.cases.toml) | nest | positive, 5 rows | in a list, a record field, a parameter, a dict of function types; `try` inside `try` |
| [chain.cases.toml](chain.cases.toml) | chain | positive, 5 rows | `try` then a method or `+`; `catch` then a method, a conversion, `min` |
| [mix-count-errors-by-variant](mix-count-errors-by-variant.kav) | mix | positive | sort rows by the kind of error |
| [misuse-unhandled-method-call](misuse-unhandled-method-call.kav) | misuse | negative | a method that can fail, not handled |
| [misuse-a-failing-function-as-one-that-cannot-fail](misuse-a-failing-function-as-one-that-cannot-fail.kav) | misuse | negative | a function that can fail as a value of a type that can't |
| [misuse-match-misses-an-error](misuse-match-misses-an-error.kav) | misuse | negative | a match that misses an error variant |
| [edges-message-in-another-script](edges-message-in-another-script.kav) | edges | positive | an Error message in Japanese |
| [fails.cases.toml](fails.cases.toml) | fails | failure, 4 rows | `main` with `! Problem`, `! Error`, `! Int`, `! String` gets the error through `try`: exit code 1 |
| [recipes-parse-a-port-setting](recipes-parse-a-port-setting.kav) | recipes | positive | one error type for each way a port setting is wrong |
| [errors-cannot-be-ignored](../../../conformance/05-errors/errors-cannot-be-ignored.kav) | misuse | conformance | a call that can fail, not handled |
| [error-with-a-message](../../../conformance/05-errors/error-with-a-message.kav) | forms | conformance | `Error(message)` and `main` returning it |
| [match-on-an-error-names-its-type](../../../conformance/05-errors/match-on-an-error-names-its-type.kav) | mix | conformance | match on an `Error` by type and variant |
| [match-on-an-error-needs-a-catch-all](../../../conformance/05-errors/match-on-an-error-needs-a-catch-all.kav) | misuse | conformance | a match on an `Error` without `_` |
| [match-on-an-error-needs-the-type-name](../../../conformance/05-errors/match-on-an-error-needs-the-type-name.kav) | misuse | conformance | a variant without its type |
| [misuse-an-optional-error-type](misuse-an-optional-error-type.kav) | misuse | negative | `! String?` |
| [main-error-exits-with-1](../../../conformance/05-errors/main-error-exits-with-1.kav) | places | conformance | `main` with `! Error` |
| n/a | layout | | made by the tool from other cases |
| n/a | stages | | `! E` is checked when compiling, and the errors it names are values at every stage; `kavach test` counts them as expected results (11.2) |
| [mix-combo-errors-from-tasks-and-time-limits.cases.toml](mix-combo-errors-from-tasks-and-time-limits.cases.toml) | mix | positive, 10 rows | a task's error from `.wait()`, matched by type and variant, the same at each wait, through a task in a task, with `context`; its own error versus `within` and `.timeout`; a cancelled task |
| [mix-combo-errors-from-agent-handlers.cases.toml](mix-combo-errors-from-agent-handlers.cases.toml) | mix | positive, 5 rows | an agent handler that passes its error on, catches it, is matched by type and variant, adds `context`, or panics: the agent serves the next send |
| [mix-combo-misuse.cases.toml](mix-combo-misuse.cases.toml) | mix | negative, 15 rows | one mistake each: unhandled calls, templates, function values, `??`, waits, `.timeout`, sends; `try` without `!`; matches that miss a variant, `ok`, or `_` on an `Error`; a bare variant; a failing function where none may fail |
| [recipes-ask-suppliers-with-a-time-limit](recipes-ask-suppliers-with-a-time-limit.kav) | recipes | positive | ask suppliers in tasks with a time limit and keep the cheapest price |
| [recipes-one-message-for-each-cause](recipes-one-message-for-each-cause.kav) | recipes | positive | a union's member still matched after `try` made it an `Error` |
