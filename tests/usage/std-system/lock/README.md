# std.system.lock

`system.lock() ! SystemError` locks the session, so another user can log in. It needs `System.critical.write` ([spec 14.25](../../../../docs/spec/14-standard-library/25-system.md#programs-ports-and-users)).

Cases never lock the machine, so there is no positive case.

| Case | Category | Check | About |
|---|---|---|---|
| n/a | basic | | it would lock the machine |
| [basic-checked-only](basic-checked-only.kav) | basic | positive | it compiles under `uses System.critical.write`; checked only, never run |
| n/a | forms | | it takes no arguments: one way to call it |
| n/a | layout | | made by the tool from the other cases (format.md); no line break changes what the call means |
| n/a | inputs | | it takes no arguments |
| n/a | types | | it takes plain values of fixed types; it has no type parameter |
| n/a | nest | | it gives nothing to use inside another expression |
| n/a | chain | | it gives nothing to chain |
| [places-check-only.cases.toml](../places-check-only.cases.toml) | places | positive, 1 row | in a helper that lists `System.critical.write`, checked only: row `lock` |
| [mix-check-only.cases.toml](../mix-check-only.cases.toml) | mix | positive, 1 row | with a `for` loop, an `if` or a `match` on its error, checked only: row `lock` |
| n/a | edges | | it takes no arguments |
| [misuse-system-is-not-enough](misuse-system-is-not-enough.kav) | misuse | negative | `uses System` doesn't cover it |
| [misuse-error-not-handled](misuse-error-not-handled.kav) | misuse | negative | its error isn't handled |
| [misuse-takes-no-arguments](misuse-takes-no-arguments.kav) | misuse | negative | a user name given |
| n/a | fails | | it fails only when it tries to change the machine, which no case does; refused under tests: conformance `tests-cant-change-the-machine` |
| n/a | recipes | | it would lock the machine |
| [stages-test-needs-uses.cases.toml](../stages-test-needs-uses.cases.toml), row `std.system.lock` | stages | negative | `main` has every capability; a `test` block without `uses` is refused at check |
