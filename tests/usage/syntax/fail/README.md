# fail

`fail value` leaves the function at once and gives `value` to the caller as its error. The value must be of the type after `!` in the signature. Spec [5.1](../../../../docs/spec/05-errors.md#51-declaring-errors).

| Case | Category | Check | About |
|---|---|---|---|
| [basic-fail-a-variant-with-fields](basic-fail-a-variant-with-fields.kav) | basic | positive | fail gives a variant with fields to the caller's catch |
| [forms.cases.toml](forms.cases.toml) | forms | positive, 7 rows | fail with a variant, a record, text and an Error made from a message |
| [forms-in-a-function-that-gives-nothing](forms-in-a-function-that-gives-nothing.kav) | forms | positive | fail in a function that writes only `! E` |
| [inputs.cases.toml](inputs.cases.toml) | inputs | positive, 9 rows | a variant, a literal field, the parameter, an expression, a const, a module constant, a call, an if, a match |
| [types.matrix.toml](types.matrix.toml) | types | positive; matrix, pairwise | an error of every type of values.toml × a function, a method, a lambda |
| [nest.cases.toml](nest.cases.toml) | nest | positive, 9 rows | in an else, an if in an if, a catch handler, two loops, a while, a block's value, after an if let, an argument, a lambda passed on with `try` |
| [places-in-a-loop](places-in-a-loop.kav) | places | positive | fail at the first bad item of a loop |
| [places-in-a-method](places-in-a-method.kav) | places | positive | fail in a method of a type |
| [places-in-a-match-arm](places-in-a-match-arm.kav) | places | positive | fail as a match arm |
| [mix-match-on-each-error](mix-match-on-each-error.kav) | mix | positive | errors from fail handled by `ok` and `err` arms |
| [edges.cases.toml](edges.cases.toml) | edges | positive, 6 rows | empty and Korean text, the smallest `Int`, the last round, after changes, the third of three checks |
| [misuse-a-value-of-another-type](misuse-a-value-of-another-type.kav) | misuse | negative | fail of text in a function that fails with `AgeError` |
| [misuse-no-error-type-in-the-signature](misuse-no-error-type-in-the-signature.kav) | misuse | negative | fail in a function without `! E` |
| [misuse-a-value-that-may-be-none.cases.toml](misuse-a-value-that-may-be-none.cases.toml) | misuse | negative, 3 rows | `none`, a list's first item, a search's result |
| [fails-reaches-main](fails-reaches-main.kav) | fails | failure | fail in `main`: `error: Bad(code: 3)` on standard error, exit code 1 |
| [fails-passed-on-to-main](fails-passed-on-to-main.kav) | fails | failure | passed on to `main` with `try`: exit code 1, the next line never runs |
| [recipes-check-a-sign-up-form](recipes-check-a-sign-up-form.kav) | recipes | positive | check sign-up forms and say why each is refused |
| [fail-and-catch-default](../../../conformance/05-errors/fail-and-catch-default.kav) | basic | conformance | fail and a catch default |
| [errors-can-be-any-type](../../../conformance/05-errors/errors-can-be-any-type.kav) | forms | conformance | fail with an `Int` or a `Float` |
| [forms-only-where-there-is-a-value](forms-only-where-there-is-a-value.kav) | forms | positive | `if let` before fail, for a value that may be `none` |
| [a-calls-catch-handles-only-its-own-error](../../../conformance/05-errors/a-calls-catch-handles-only-its-own-error.kav) | places | conformance | fail inside a catch handler |
| [errors-are-not-failures](../../../conformance/11-testing/errors-are-not-failures.kav) | stages | conformance | under `kavach test`, a `fail` for a generated value is an expected result, not a failure |
| n/a | layout | | made by the tool from other cases |
| n/a | chain | | `fail` leaves the function and gives no value, so nothing follows it (5.1); what the caller does with the error is [catch's](../catch/README.md) chain |
| [mix-combo-fail-in-places.cases.toml](mix-combo-fail-in-places.cases.toml) | mix | positive, 7 rows | `fail` in a `for`, a `while`, a guarded match arm, an `if let`, a lambda given to `map`, a method, a conversion's catch handler |
| [edges-combo-error-values.cases.toml](edges-combo-error-values.cases.toml) | edges | positive, 11 rows | the smallest `Int`, Japanese text, and list, optional, record, `Float`, `Bool` and `Char`, tuple and dict fields, as print shows them |
| [edges-combo-main-fails-with-each-shape.cases.toml](edges-combo-main-fails-with-each-shape.cases.toml) | edges | failure, 8 rows | `fail` in `main` with each error shape: `error: <shown>` on standard error, exit code 1 |
