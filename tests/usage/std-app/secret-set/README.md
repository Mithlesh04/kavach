# std.app.secret_set

`app.secret_set(service, name, secret value) ! AppError` keeps `value` in the system's secret store under `service` and `name`, in place of what was there. `value` is a `secret` parameter (8.7). `service` and `name` are not empty, `service` holds no `/`, and `value` is at most 2,560 bytes; anything else is `Unavailable`. It needs `Keychain`. Linux and macOS fail with `Unavailable` for now. Under `kavach test` the store is a fake in memory, empty at the start. Spec [14.30](../../../../docs/spec/14-standard-library/30-app.md).

| Case | Category | Check | About |
|---|---|---|---|
| [basic-remember-a-token](basic-remember-a-token.kav) | basic | positive | the spec's `remember` and `saved_token` |
| [conformance: app-secret-store-is-faked-in-tests](../../../conformance/14-standard-library/app-secret-store-is-faked-in-tests.kav) | basic | conformance | kept, replaced, removed: already a conformance test, linked, not copied |
| [conformance: app-secret-names-are-checked](../../../conformance/14-standard-library/app-secret-names-are-checked.kav) | edges | conformance | empty names, a `/`, 2,560 bytes and one past |
| [conformance: app-secrets-need-keychain](../../../conformance/14-standard-library/app-secrets-need-keychain.kav) | misuse | conformance | without `uses Keychain` |
| [forms-named-arguments.cases.toml](../forms-named-arguments.cases.toml) | forms | positive, 1 row | arguments passed by name |
| [inputs-values-from-elsewhere.cases.toml](../inputs-values-from-elsewhere.cases.toml) | inputs | positive, 1 row | arguments from variables, expressions and calls |
| [types-each-type.cases.toml](../types-each-type.cases.toml) | types | positive, 1 row | the types it takes and gives, written out |
| [places-where-it-may-appear.cases.toml](../places-where-it-may-appear.cases.toml) | places | positive, 1 row | in a function, a lambda, a loop, a `match` arm and a task |
| [mix-with-other-features.cases.toml](../mix-with-other-features.cases.toml) | mix | positive, 1 row | with files, dicts, records, optionals, `catch` and loops |
| [edges-limits.cases.toml](../edges-limits.cases.toml) | edges | positive, 2 rows | Unicode and one-letter names, the ends of each limit, nothing scripted |
| [misuse-wrong-arguments-or-capability.cases.toml](../misuse-wrong-arguments-or-capability.cases.toml) | misuse | negative, 1 row | arguments of the wrong type or number, a missing capability, or a secret printed |
| [fails-unavailable-in-a-test.cases.toml](../fails-unavailable-in-a-test.cases.toml) | fails | failure, 2 rows | `Unavailable` from a value 14.30 refuses: the test fails |
| [recipes-sign-in-and-stay-signed-in](recipes-sign-in-and-stay-signed-in.kav) | recipes | positive | a program keeps the person's token after they sign in, so the next start finds them signed in |
| n/a | layout | | made by the tool from the other cases (format.md): no line break changes what a call means |
| n/a | stages | | no contract on a value: every mistake is an error value (`AppError.Unavailable`) found only while running, so a value known while compiling and one worked out while running give the same |
| n/a | nest, chain | | it gives nothing, so it is neither inside an expression nor has a result to chain from |
