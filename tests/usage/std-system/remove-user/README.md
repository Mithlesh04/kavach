# std.system.remove_user

`system.remove_user(name) ! SystemError` deletes a user account and its home folder. It needs `System.critical.write` ([spec 14.25](../../../../docs/spec/14-standard-library/25-system.md#programs-ports-and-users)).

Cases never remove a user, so there is no positive case. The one failure that changes nothing, a name holding a NUL, is still an open question in the spec, so it isn't written.

| Case | Category | Check | About |
|---|---|---|---|
| n/a | basic | | it would change the machine |
| n/a | inputs | | it would change the machine |
| n/a | nest | | it gives nothing to use inside another expression |
| n/a | chain | | it gives nothing to chain |
| n/a | edges | | the NUL rule is an open question in 14.25 |
| [misuse-system-is-not-enough](misuse-system-is-not-enough.kav) | misuse | negative | `uses System` doesn't cover it |
| [misuse-name-is-text](misuse-name-is-text.kav) | misuse | negative | a number in place of a name |
| n/a | recipes | | it would change the machine |
| [stages-test-needs-uses.cases.toml](../stages-test-needs-uses.cases.toml), row `std.system.remove_user` | stages | negative | `main` has every capability; a `test` block without `uses` is refused at check |
