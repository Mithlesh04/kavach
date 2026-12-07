# std.system.terminate

`system.terminate(pid, force: false) ! SystemError` ends program `pid`: asked to stop, or, with `force`, stopped at once. It needs `System.critical.write` and the system's own permission ([spec 14.25](../../../../docs/spec/14-standard-library/25-system.md#programs-ports-and-users)).

Cases never end a program, so there is no positive case: a program a case started itself has no pid it can read (`Child` has none, 14.23). The spec doesn't say what `terminate` gives for a pid no program has (see the group README's open questions); a conformance test fixes it as `NotFound`, linked below, so it isn't written again.

| Case | Category | Check | About |
|---|---|---|---|
| n/a | basic | | it ends a program: never run in a case |
| n/a | inputs | | it ends a program: never run in a case |
| n/a | nest | | it ends a program: never run in a case |
| n/a | chain | | it gives nothing to chain |
| n/a | edges | | it ends a program: never run in a case |
| [misuse-system-is-not-enough](misuse-system-is-not-enough.kav) | misuse | negative | `uses System` doesn't cover it |
| [misuse-pid-is-a-number](misuse-pid-is-a-number.kav) | misuse | negative | a pid given as text |
| [misuse-error-not-handled](misuse-error-not-handled.kav) | misuse | negative | its error isn't handled |
| n/a | recipes | | it ends a program: never run in a case |
| [conformance: system-critical-read-does-not-cover-write](../../../conformance/14-standard-library/system-critical-read-does-not-cover-write.kav) | misuse | negative | `System.critical.read` doesn't cover it |
| [conformance: tests-cant-change-the-machine](../../../conformance/14-standard-library/tests-cant-change-the-machine.kav) | fails | failure | refused while tests run |
| [conformance: system-programs-ports-and-users](../../../conformance/14-standard-library/system-programs-ports-and-users.kav) | fails | failure | a pid no program has is `NotFound` |
| [stages-test-needs-uses.cases.toml](../stages-test-needs-uses.cases.toml), row `std.system.terminate` | stages | negative | `main` has every capability; a `test` block without `uses` is refused at check |
