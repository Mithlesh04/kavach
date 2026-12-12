# std.app.secret_remove

`app.secret_remove(service, name) ! AppError` removes what the system's secret store keeps under `service` and `name`; when nothing is kept there, it does nothing. It needs `Keychain`. Linux and macOS fail with `Unavailable` for now. Spec [14.30](../../../../docs/spec/14-standard-library/30-app.md).

| Case | Category | Check | About |
|---|---|---|---|
| [basic-sign-out-forgets-the-token](basic-sign-out-forgets-the-token.kav) | basic | positive | removed, then removed again, then `none` |
| [conformance: app-secret-store-is-faked-in-tests](../../../conformance/14-standard-library/app-secret-store-is-faked-in-tests.kav) | basic | conformance | removing twice is no error: already a conformance test, linked, not copied |
| [conformance: app-secrets-need-keychain](../../../conformance/14-standard-library/app-secrets-need-keychain.kav) | misuse | conformance | without `uses Keychain` |
| n/a | forms, layout, inputs, types, nest, chain, places, mix, edges, misuse, fails, recipes, stages | | `std.app` is experimental (spec [12.8](../../../../docs/spec/12-maintainability.md#128-stable-and-experimental-features)): `basic` cases only until it is stable |
