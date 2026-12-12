# secret

`secret` marks a field, a variant's field, a parameter or a result (`-> secret T`) that holds a secret. The compiler tracks it wherever it goes: it can't reach `print`, text, a prompt, an error message or a log, and anything made from it is secret too. `reveal(value)` lets one through, visibly. Spec [8.7](../../../../docs/spec/08-capabilities-and-agents/07-secrets.md), [2.11](../../../../docs/spec/02-types/11-secret-fields.md).

| Case | Category | Check | About |
|---|---|---|---|
| [basic-field-prints-hidden](basic-field-prints-hidden.kav) | basic | positive | a secret field prints as `<secret>`; `reveal` of its length |
| [forms-parameter-and-result](forms-parameter-and-result.kav) | forms | positive | a `secret` parameter and a `-> secret String` result |
| [inputs.cases.toml](inputs.cases.toml) | inputs | positive, 7 rows | from a field, a variant's field, a `-> secret` result, a `secret` parameter, a `const`, a `let` given one later, a method of a secret |
| [types.matrix.toml](types.matrix.toml) | types | positive; matrix, each | a secret field of every type from values.toml prints `<secret>`; `reveal` shows it |
| [nest.cases.toml](nest.cases.toml) | nest | positive, 6 rows | a record with a secret inside a record, a list, a dict, a variant, a tuple; an optional secret field |
| [chain.cases.toml](chain.cases.toml) | chain | positive, 4 rows | methods then `reveal`, `reveal` then methods |
| [places-union-variant](places-union-variant.kav) | places | positive | a variant's secret field |
| [places-implementation-field](places-implementation-field.kav) | places | positive | an implementation's key, from the environment |
| [mix-copy-with-keeps-it-hidden](mix-copy-with-keeps-it-hidden.kav) | mix | positive | a copy made with `with` |
| [edges.cases.toml](edges.cases.toml) | edges | positive, 6 rows | an empty secret, a Devanagari one, an `if` and a `match` on a secret, a comparison revealed |
| [misuse.cases.toml](misuse.cases.toml) | misuse | negative, 10 rows | printed, a method's result, a length, a list, text, `debug`, a plain parameter, a built-in method's argument, a plain field, an `if` branch |
| [misuse-map-takes-out-a-secret](misuse-map-takes-out-a-secret.kav) | misuse | negative | `cards.map(c => c.number)` |
| [recipes-check-a-pin](recipes-check-a-pin.kav) | recipes | positive | a PIN compared, only the match revealed |
| [stages-fake-env-is-still-secret](stages-fake-env-is-still-secret.kav) | stages | negative | Under kavach test with Env = fake no real variable is read, but the value is still a secret, so printing it is refused by kavach check. |
| [stages-refused-where-it-never-runs](stages-refused-where-it-never-runs.kav) | stages | negative | Secrets are tracked while compiling, not while running, so kavach check refuses a secret printed in a branch that can never run. |
| n/a | layout | | made by the tool from the cases above; no line break changes what is secret (1.1) |
| n/a | fails | | secrets are tracked while compiling (8.7); nothing about them fails while running |

Already in the conformance tests: secrets in text, in built-in methods, in non-secret parameters, in lists, in loops and branches, returning one without `-> secret` ([tests/conformance/08-capabilities](../../../conformance/08-capabilities/README.md)).
