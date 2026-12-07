# secret

`secret` marks a field, a variant's field, a parameter or a result (`-> secret T`) that holds a secret. The compiler tracks it wherever it goes: it can't reach `print`, text, a prompt, an error message or a log, and anything made from it is secret too. `reveal(value)` lets one through, visibly. Spec [8.7](../../../../docs/spec/08-capabilities-and-agents/07-secrets.md), [2.11](../../../../docs/spec/02-types/11-secret-fields.md).

| Case | Category | Check | About |
|---|---|---|---|
| [basic-field-prints-hidden](basic-field-prints-hidden.kav) | basic | positive | a secret field prints as `<secret>`; `reveal` of its length |
| [forms-parameter-and-result](forms-parameter-and-result.kav) | forms | positive | a `secret` parameter and a `-> secret String` result |
| [places-union-variant](places-union-variant.kav) | places | positive | a variant's secret field |
| [places-implementation-field](places-implementation-field.kav) | places | positive | an implementation's key, from the environment |
| [mix-copy-with-keeps-it-hidden](mix-copy-with-keeps-it-hidden.kav) | mix | positive | a copy made with `with` |
| [misuse-map-takes-out-a-secret](misuse-map-takes-out-a-secret.kav) | misuse | negative | `cards.map(c => c.number)` |
| [stages-fake-env-is-still-secret](stages-fake-env-is-still-secret.kav) | stages | negative | Under kavach test with Env = fake no real variable is read, but the value is still a secret, so printing it is refused by kavach check. |
| [stages-refused-where-it-never-runs](stages-refused-where-it-never-runs.kav) | stages | negative | Secrets are tracked while compiling, not while running, so kavach check refuses a secret printed in a branch that can never run. |

Already in the conformance tests: secrets in text, in built-in methods, in non-secret parameters, in lists, in loops and branches, returning one without `-> secret` ([tests/conformance/08-capabilities](../../../conformance/08-capabilities/README.md)).
