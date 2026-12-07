# std.system.apps

`system.apps() -> [App]` lists the applications installed: `App(name:, version:, maker:)`. It needs `System.critical.read`, which `uses System` doesn't cover ([spec 14.25](../../../../docs/spec/14-standard-library/25-system.md#every-part-of-the-machine)). What a machine has installed is private, so cases print only a count's sign.

| Case | Category | Check | About |
|---|---|---|---|
| [basic-count-installed](basic-count-installed.kav) | basic | positive | read with `uses System.critical.read` |
| n/a | inputs | | it takes no arguments |
| n/a | nest | | the list is private: a case may not print or combine it |
| n/a | chain | | the list is private: a case may not print or combine it |
| n/a | edges | | no argument to push to an edge |
| [misuse-no-uses-clause](misuse-no-uses-clause.kav) | misuse | negative | a `pub fn` without `uses` |
| [recipes-is-a-tool-installed](recipes-is-a-tool-installed.kav) | recipes | positive | whether an application is installed, on apps written in the case |
| [conformance: system-apps-need-critical-read](../../../conformance/14-standard-library/system-apps-need-critical-read.kav) | misuse | negative | `uses System` doesn't cover it |
| [stages-test-needs-uses.cases.toml](../stages-test-needs-uses.cases.toml), row `std.system.apps` | stages | negative | `main` has every capability; a `test` block without `uses` is refused at check |
