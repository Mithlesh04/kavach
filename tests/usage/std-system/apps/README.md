# std.system.apps

`system.apps() -> [App]` lists the applications installed: `App(name:, version:, maker:)`. It needs `System.critical.read`, which `uses System` doesn't cover ([spec 14.25](../../../../docs/spec/14-standard-library/25-system.md#every-part-of-the-machine)). What a machine has installed is private, so cases print only a count's sign.

| Case | Category | Check | About |
|---|---|---|---|
| [basic-count-installed](basic-count-installed.kav) | basic | positive | read with `uses System.critical.read` |
| n/a | forms | | it takes no arguments: one way to call it |
| n/a | layout | | made by the tool from the other cases (format.md); no line break changes what the call means |
| n/a | inputs | | it takes no arguments |
| n/a | types | | it takes nothing and gives a value of one fixed type; it has no type parameter |
| n/a | nest | | the list is private: a case may not print or combine it |
| n/a | chain | | the list is private: a case may not print or combine it |
| [places-in-a-spawned-task.cases.toml](../places-in-a-spawned-task.cases.toml) | places | positive, 1 row | read in a helper a spawned task runs: row `apps` |
| [mix-in-a-record.cases.toml](../mix-in-a-record.cases.toml) | mix | positive, 1 row | checked into an anonymous record's field: row `apps` |
| n/a | edges | | no argument to push to an edge |
| [misuse-no-uses-clause](misuse-no-uses-clause.kav) | misuse | negative | a `pub fn` without `uses` |
| [conformance: system-apps-need-critical-read](../../../conformance/14-standard-library/system-apps-need-critical-read.kav) | misuse | negative | `uses System` doesn't cover it |
| n/a | fails | | nothing here fails: what a system doesn't say comes back as `""`, 0 or an empty list (14.25) |
| [recipes-is-a-tool-installed](recipes-is-a-tool-installed.kav) | recipes | positive | whether an application is installed, on apps written in the case |
| [stages-test-needs-uses.cases.toml](../stages-test-needs-uses.cases.toml), row `std.system.apps` | stages | negative | `main` has every capability; a `test` block without `uses` is refused at check |
