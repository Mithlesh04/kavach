# std.system.lock

`system.lock() ! SystemError` locks the session, so another user can log in. It needs `System.critical.write` ([spec 14.25](../../../../docs/spec/14-standard-library/25-system.md#programs-ports-and-users)).

Cases never lock the machine, so there is no positive case.

| Case | Category | Check | About |
|---|---|---|---|
| n/a | basic | | it would lock the machine |
| n/a | inputs | | it takes no arguments |
| n/a | nest | | it gives nothing to use inside another expression |
| n/a | chain | | it gives nothing to chain |
| n/a | edges | | it takes no arguments |
| [misuse-system-is-not-enough](misuse-system-is-not-enough.kav) | misuse | negative | `uses System` doesn't cover it |
| [misuse-error-not-handled](misuse-error-not-handled.kav) | misuse | negative | its error isn't handled |
| [misuse-takes-no-arguments](misuse-takes-no-arguments.kav) | misuse | negative | a user name given |
| n/a | recipes | | it would lock the machine |
| [stages-test-needs-uses.cases.toml](../stages-test-needs-uses.cases.toml), row `std.system.lock` | stages | negative | `main` has every capability; a `test` block without `uses` is refused at check |
