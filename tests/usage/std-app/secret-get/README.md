# std.app.secret_get

`app.secret_get(service, name) -> secret String? ! AppError` gives the value the system's secret store keeps under `service` and `name`, as a secret (8.7), or `none` when nothing is kept there. Printing it needs `reveal`. It needs `Keychain`. Linux and macOS fail with `Unavailable` for now. Under `kavach test` the store is a fake in memory, empty at the start. Spec [14.30](../../../../docs/spec/14-standard-library/30-app.md).

| Case | Category | Check | About |
|---|---|---|---|
| [basic-signed-in-when-a-token-is-kept](basic-signed-in-when-a-token-is-kept.kav) | basic | positive | `none` before a token is kept, a value after |
| [conformance: app-secret-store-is-faked-in-tests](../../../conformance/14-standard-library/app-secret-store-is-faked-in-tests.kav) | basic | conformance | read back after `secret_set`: already a conformance test, linked, not copied |
| [conformance: app-secret-values-stay-secret](../../../conformance/14-standard-library/app-secret-values-stay-secret.kav) | misuse | conformance | printing the value without `reveal` |
| [conformance: app-secrets-need-keychain](../../../conformance/14-standard-library/app-secrets-need-keychain.kav) | misuse | conformance | without `uses Keychain` |
| [forms-named-arguments.cases.toml](../forms-named-arguments.cases.toml) | forms | positive, 1 row | arguments passed by name |
| [inputs-values-from-elsewhere.cases.toml](../inputs-values-from-elsewhere.cases.toml) | inputs | positive, 1 row | arguments from variables, expressions and calls |
| [types-each-type.cases.toml](../types-each-type.cases.toml) | types | positive, 1 row | the types it takes and gives, written out |
| [nest-inside-expressions.cases.toml](../nest-inside-expressions.cases.toml) | nest | positive, 1 row | inside another expression |
| [chain-results-feed-on.cases.toml](../chain-results-feed-on.cases.toml) | chain | positive, 1 row | its result feeds the next call |
| [places-where-it-may-appear.cases.toml](../places-where-it-may-appear.cases.toml) | places | positive, 1 row | in a function, a lambda, a loop, a `match` arm and a task |
| [mix-with-other-features.cases.toml](../mix-with-other-features.cases.toml) | mix | positive, 1 row | with files, dicts, records, optionals, `catch` and loops |
| [edges-limits.cases.toml](../edges-limits.cases.toml) | edges | positive, 1 row | Unicode and one-letter names, the ends of each limit, nothing scripted |
| [misuse-wrong-arguments-or-capability.cases.toml](../misuse-wrong-arguments-or-capability.cases.toml) | misuse | negative, 1 row | arguments of the wrong type or number, a missing capability, or a secret printed |
| [fails-unavailable-in-a-test.cases.toml](../fails-unavailable-in-a-test.cases.toml) | fails | failure, 1 row | `Unavailable` from a value 14.30 refuses: the test fails |
| [recipes-start-signed-in-or-ask](recipes-start-signed-in-or-ask.kav) | recipes | positive | at start a program checks the store for a token: signed in when one is kept, else it asks the person to sign in |
| n/a | layout | | made by the tool from the other cases (format.md): no line break changes what a call means |
| n/a | stages | | no contract on a value: every mistake is an error value (`AppError.Unavailable`) found only while running, so a value known while compiling and one worked out while running give the same |
