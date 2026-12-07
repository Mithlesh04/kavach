# std.system.running

`system.running() -> [RunningApp]` lists each program running: `RunningApp(pid:, name:, path:, memory:)`, `memory` its resident bytes, `path` `""` where the system doesn't show it. It needs `System.critical.read` ([spec 14.25](../../../../docs/spec/14-standard-library/25-system.md#programs-ports-and-users)). Other people's programs are private, so cases print only a check of the list's shape.

| Case | Category | Check | About |
|---|---|---|---|
| [basic-programs-with-memory](basic-programs-with-memory.kav) | basic | positive | every `memory` is 0 or more |
| n/a | inputs | | it takes no arguments |
| n/a | nest | | the list is private: a case may not print or combine it |
| n/a | chain | | the list is private: a case may not print or combine it |
| n/a | edges | | no argument to push to an edge |
| [misuse-no-uses-clause](misuse-no-uses-clause.kav) | misuse | negative | a `pub fn` without `uses` |
| [recipes-biggest-program](recipes-biggest-program.kav) | recipes | positive | the program holding the most memory, on programs written in the case |
| [conformance: system-running-needs-critical-read](../../../conformance/14-standard-library/system-running-needs-critical-read.kav) | misuse | negative | `uses System` doesn't cover it |
| [stages-test-needs-uses.cases.toml](../stages-test-needs-uses.cases.toml), row `std.system.running` | stages | negative | `main` has every capability; a `test` block without `uses` is refused at check |
