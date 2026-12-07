# fail

`fail value` leaves the function at once and gives `value` to the caller as its error. The value must be of the type after `!` in the signature. Spec [5.1](../../../../docs/spec/05-errors.md#51-declaring-errors).

| Case | Category | Check | About |
|---|---|---|---|
| [basic-fail-a-variant-with-fields](basic-fail-a-variant-with-fields.kav) | basic | positive | fail gives a variant with fields to the caller's catch |
| [forms.cases.toml](forms.cases.toml) | forms | positive, 7 rows | fail with a variant, a record, text and an Error made from a message |
| [forms-in-a-function-that-gives-nothing](forms-in-a-function-that-gives-nothing.kav) | forms | positive | fail in a function that writes only `! E` |
| [places-in-a-loop](places-in-a-loop.kav) | places | positive | fail at the first bad item of a loop |
| [places-in-a-method](places-in-a-method.kav) | places | positive | fail in a method of a type |
| [places-in-a-match-arm](places-in-a-match-arm.kav) | places | positive | fail as a match arm |
| [mix-match-on-each-error](mix-match-on-each-error.kav) | mix | positive | errors from fail handled by `ok` and `err` arms |
| [misuse-a-value-of-another-type](misuse-a-value-of-another-type.kav) | misuse | negative | fail of text in a function that fails with `AgeError` |
| [misuse-no-error-type-in-the-signature](misuse-no-error-type-in-the-signature.kav) | misuse | negative | fail in a function without `! E` |
| [recipes-check-a-sign-up-form](recipes-check-a-sign-up-form.kav) | recipes | positive | check sign-up forms and say why each is refused |
| [fail-and-catch-default](../../../conformance/05-errors/fail-and-catch-default.kav) | basic | conformance | fail and a catch default |
| [errors-can-be-any-type](../../../conformance/05-errors/errors-can-be-any-type.kav) | forms | conformance | fail with an `Int` or a `Float` |
| [a-calls-catch-handles-only-its-own-error](../../../conformance/05-errors/a-calls-catch-handles-only-its-own-error.kav) | places | conformance | fail inside a catch handler |
| [errors-are-not-failures](../../../conformance/11-testing/errors-are-not-failures.kav) | stages | conformance | under `kavach test`, a `fail` for a generated value is an expected result, not a failure |
| n/a | layout | | made by the tool from other cases |
