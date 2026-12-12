# std.system.remove_user

`system.remove_user(name) ! SystemError` deletes a user account and its home folder. It needs `System.critical.write` ([spec 14.25](../../../../docs/spec/14-standard-library/25-system.md#programs-ports-and-users)).

Cases never remove a user, so there is no positive case. The one failure that changes nothing, a name holding a NUL, is still an open question in the spec, so it isn't written.

| Case | Category | Check | About |
|---|---|---|---|
| n/a | basic | | it would change the machine |
| [basic-checked-only](basic-checked-only.kav) | basic | positive | it compiles under `uses System.critical.write`; checked only, never run |
| [forms-check-only.cases.toml](../forms-check-only.cases.toml) | forms | positive, 1 row | every argument by name, checked only: row `remove_user` |
| n/a | layout | | made by the tool from the other cases (format.md); no line break changes what the call means |
| n/a | inputs | | it would change the machine |
| n/a | types | | it takes plain values of fixed types; it has no type parameter |
| n/a | nest | | it gives nothing to use inside another expression |
| n/a | chain | | it gives nothing to chain |
| [places-check-only.cases.toml](../places-check-only.cases.toml) | places | positive, 1 row | in a helper that lists `System.critical.write`, checked only: row `remove_user` |
| [mix-check-only.cases.toml](../mix-check-only.cases.toml) | mix | positive, 1 row | with a `for` loop, an `if` or a `match` on its error, checked only: row `remove_user` |
| n/a | edges | | the NUL rule is an open question in 14.25 |
| [misuse-system-is-not-enough](misuse-system-is-not-enough.kav) | misuse | negative | `uses System` doesn't cover it |
| [misuse-name-is-text](misuse-name-is-text.kav) | misuse | negative | a number in place of a name |
| n/a | fails | | it fails only when it tries to change the machine, which no case does; refused under tests: conformance `tests-cant-change-the-machine` |
| n/a | recipes | | it would change the machine |
| [stages-test-needs-uses.cases.toml](../stages-test-needs-uses.cases.toml), row `std.system.remove_user` | stages | negative | `main` has every capability; a `test` block without `uses` is refused at check |
