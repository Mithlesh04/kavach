# std.app.secret_set

`app.secret_set(service, name, secret value) ! AppError` keeps `value` in the system's secret store under `service` and `name`, in place of what was there. `value` is a `secret` parameter (8.7). `service` and `name` are not empty, `service` holds no `/`, and `value` is at most 2,560 bytes; anything else is `Unavailable`. It needs `Keychain`. Linux and macOS fail with `Unavailable` for now. Under `kavach test` the store is a fake in memory, empty at the start. Spec [14.30](../../../../docs/spec/14-standard-library/30-app.md).

| Case | Category | Check | About |
|---|---|---|---|
| [basic-remember-a-token](basic-remember-a-token.kav) | basic | positive | the spec's `remember` and `saved_token` |
| [conformance: app-secret-store-is-faked-in-tests](../../../conformance/14-standard-library/app-secret-store-is-faked-in-tests.kav) | basic | conformance | kept, replaced, removed: already a conformance test, linked, not copied |
| [conformance: app-secret-names-are-checked](../../../conformance/14-standard-library/app-secret-names-are-checked.kav) | edges | conformance | empty names, a `/`, 2,560 bytes and one past |
| [conformance: app-secrets-need-keychain](../../../conformance/14-standard-library/app-secrets-need-keychain.kav) | misuse | conformance | without `uses Keychain` |
| n/a | forms, layout, inputs, types, nest, chain, places, mix, edges, misuse, fails, recipes, stages | | `std.app` is experimental (spec [12.8](../../../../docs/spec/12-maintainability.md#128-stable-and-experimental-features)): `basic` cases only until it is stable |
