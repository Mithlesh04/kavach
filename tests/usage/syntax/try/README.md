# try

`try call` gives the call's value, or passes its error on to the caller. It works when the callee's error is part of the caller's error type. Spec [5.2](../../../../docs/spec/05-errors.md#52-try-pass-the-error-on).

| Case | Category | Check | About |
|---|---|---|---|
| [basic-two-calls-in-a-row](basic-two-calls-in-a-row.kav) | basic | positive | the first error passes on and the second call doesn't run |
| [forms-into-a-union-of-error-types](forms-into-a-union-of-error-types.kav) | forms | positive | try into a union whose members are error types |
| [forms-into-the-error-catch-all](forms-into-the-error-catch-all.kav) | forms | positive | try of two error types into `! Error` |
| [forms-a-call-that-gives-nothing](forms-a-call-that-gives-nothing.kav) | forms | positive | try as a statement, on a call with no value |
| [inputs.cases.toml](inputs.cases.toml) | inputs | positive, 10 rows | a call, a method, a function value, a lambda, `map` and `sum` given a function that can fail, a `try` in an argument, a conversion into `! Error`, a generic function that keeps the error |
| [types.matrix.toml](types.matrix.toml) | types | positive; matrix, pairwise | a call giving every type from values.toml, into its own error type or `! Error`, kept, last or in a list |
| [chain.cases.toml](chain.cases.toml) | chain | positive, 6 rows | `(try load()).trim()`, `.upper()`, `.len()`, a second call that can fail, a method of a found record |
| [places-in-a-method](places-in-a-method.kav) | places | positive | try inside a method |
| [places-in-a-match-arm](places-in-a-match-arm.kav) | places | positive | try gives one match arm's value |
| [places-in-a-test-block](places-in-a-test-block.kav) | places | positive | try in a test block that passes |
| [places-in-a-list-literal-for](places-in-a-list-literal-for.kav) | places | positive | try inside a list literal's `for`: the first bad text passes its error on |
| [mix-a-function-value-with-a-generic-error](mix-a-function-value-with-a-generic-error.kav) | mix | positive | a generic function passes on its function value's error |
| [misuse-on-a-call-that-cannot-fail](misuse-on-a-call-that-cannot-fail.kav) | misuse | warning | try on a call that can't fail |
| [fails-in-a-test-block](fails-in-a-test-block.kav) | fails | failure | a failing try fails its test |
| [edges-through-three-calls](edges-through-three-calls.kav) | edges | positive | the error reaches the top unchanged |
| [recipes-read-name-and-age-lines](recipes-read-name-and-age-lines.kav) | recipes | positive | read lines into records, stop at the first bad one |
| [try-passes-errors-on](../../../conformance/05-errors/try-passes-errors-on.kav) | basic | conformance | try passes an error on |
| [try-needs-a-matching-error-type](../../../conformance/05-errors/try-needs-a-matching-error-type.kav) | misuse | conformance | try in a function without `!` |
| [built-in-methods-pass-a-functions-error-on](../../../conformance/05-errors/built-in-methods-pass-a-functions-error-on.kav) | places | conformance | try in a lambda given to `map`, `sum`, `update` |
| [try-deep-inside-an-argument](../../../conformance/05-errors/try-deep-inside-an-argument.kav) | nest | conformance | try deep inside an argument |
| [main-error-exits-with-1](../../../conformance/05-errors/main-error-exits-with-1.kav) | fails | conformance | try in `main` ends the program with code 1 |
| n/a | layout | | made by the tool from other cases |
| n/a | stages | | an error `try` passes on is a value at every stage, and `kavach test` counts it as an expected result, as [errors-are-not-failures](../../../conformance/11-testing/errors-are-not-failures.kav) shows for `fail` |
| [nest-combo-depth-and-catch-level.cases.toml](nest-combo-depth-and-catch-level.cases.toml) | nest | positive, 11 rows | an error raised 1, 2, 3 and 5 calls deep, passed up with `try` and caught at each level in turn or in `main` |
| [edges-combo-depth-reaches-main.cases.toml](edges-combo-depth-reaches-main.cases.toml) | edges | failure, 4 rows | an error raised 1, 2, 3 and 5 calls deep, passed up with `try` by every level and `main`: exit code 1 |
| [mix-combo-function-shapes.cases.toml](mix-combo-function-shapes.cases.toml) | mix | positive, 15 rows | `try` through recursion, a lambda, a closure, methods, a generic function, function values in a field and a dict, `filter` and `sort_by`, a named argument, a block, a match arm, an `if let`, a `while` |
| [mix-combo-nothing-to-pass-on.cases.toml](mix-combo-nothing-to-pass-on.cases.toml) | mix | warning, 6 rows | `try` or `catch` on a text literal's conversion, a lambda, a method, a `map`, a caught value and a function value that can't fail |
| [recipes-read-settings-through-three-layers](recipes-read-settings-through-three-layers.kav) | recipes | positive | settings lines split, read and stored, each layer passing its error up, one match naming it |
