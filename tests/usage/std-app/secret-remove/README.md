# std.app.secret_remove

`app.secret_remove(service, name) ! AppError` removes what the system's secret store keeps under `service` and `name`; when nothing is kept there, it does nothing. It needs `Keychain`. Linux and macOS fail with `Unavailable` for now. Spec [14.30](../../../../docs/spec/14-standard-library/30-app.md).

| Case | Category | Check | About |
|---|---|---|---|
| [basic-sign-out-forgets-the-token](basic-sign-out-forgets-the-token.kav) | basic | positive | removed, then removed again, then `none` |
| [conformance: app-secret-store-is-faked-in-tests](../../../conformance/14-standard-library/app-secret-store-is-faked-in-tests.kav) | basic | conformance | removing twice is no error: already a conformance test, linked, not copied |
| [conformance: app-secrets-need-keychain](../../../conformance/14-standard-library/app-secrets-need-keychain.kav) | misuse | conformance | without `uses Keychain` |
| [forms-named-arguments.cases.toml](../forms-named-arguments.cases.toml) | forms | positive, 1 row | arguments passed by name |
| [inputs-values-from-elsewhere.cases.toml](../inputs-values-from-elsewhere.cases.toml) | inputs | positive, 1 row | arguments from variables, expressions and calls |
| [types-each-type.cases.toml](../types-each-type.cases.toml) | types | positive, 1 row | the types it takes and gives, written out |
| [places-where-it-may-appear.cases.toml](../places-where-it-may-appear.cases.toml) | places | positive, 1 row | in a function, a lambda, a loop, a `match` arm and a task |
| [mix-with-other-features.cases.toml](../mix-with-other-features.cases.toml) | mix | positive, 1 row | with files, dicts, records, optionals, `catch` and loops |
| [edges-limits.cases.toml](../edges-limits.cases.toml) | edges | positive, 1 row | Unicode and one-letter names, the ends of each limit, nothing scripted |
| [misuse-wrong-arguments-or-capability.cases.toml](../misuse-wrong-arguments-or-capability.cases.toml) | misuse | negative, 1 row | arguments of the wrong type or number, a missing capability, or a secret printed |
| [fails-unavailable-in-a-test.cases.toml](../fails-unavailable-in-a-test.cases.toml) | fails | failure, 1 row | `Unavailable` from a value 14.30 refuses: the test fails |
| [recipes-sign-out-everywhere](recipes-sign-out-everywhere.kav) | recipes | positive | signing out on a shared machine removes the person's token, so the next start asks them to sign in again |
| n/a | layout | | made by the tool from the other cases (format.md): no line break changes what a call means |
| n/a | stages | | no contract on a value: every mistake is an error value (`AppError.Unavailable`) found only while running, so a value known while compiling and one worked out while running give the same |
| n/a | nest, chain | | it gives nothing, so it is neither inside an expression nor has a result to chain from |
