# std.app.secret_get

`app.secret_get(service, name) -> secret String? ! AppError` gives the value the system's secret store keeps under `service` and `name`, as a secret (8.7), or `none` when nothing is kept there. Printing it needs `reveal`. It needs `Keychain`. Linux and macOS fail with `Unavailable` for now. Under `kavach test` the store is a fake in memory, empty at the start. Spec [14.30](../../../../docs/spec/14-standard-library/30-app.md).

| Case | Category | Check | About |
|---|---|---|---|
| [basic-signed-in-when-a-token-is-kept](basic-signed-in-when-a-token-is-kept.kav) | basic | positive | `none` before a token is kept, a value after |
| [conformance: app-secret-store-is-faked-in-tests](../../../conformance/14-standard-library/app-secret-store-is-faked-in-tests.kav) | basic | conformance | read back after `secret_set`: already a conformance test, linked, not copied |
| [conformance: app-secret-values-stay-secret](../../../conformance/14-standard-library/app-secret-values-stay-secret.kav) | misuse | conformance | printing the value without `reveal` |
| [conformance: app-secrets-need-keychain](../../../conformance/14-standard-library/app-secrets-need-keychain.kav) | misuse | conformance | without `uses Keychain` |
| n/a | forms, layout, inputs, types, nest, chain, places, mix, edges, misuse, fails, recipes, stages | | `std.app` is experimental (spec [12.8](../../../../docs/spec/12-maintainability.md#128-stable-and-experimental-features)): `basic` cases only until it is stable |
