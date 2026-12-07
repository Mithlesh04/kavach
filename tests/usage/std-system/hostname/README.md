# std.system.hostname

`system.hostname() -> String` gives the machine's name on its network. It needs `System` ([spec 14.25](../../../../docs/spec/14-standard-library/25-system.md)). The name is private to the machine, so cases never print or compare it.

| Case | Category | Check | About |
|---|---|---|---|
| [basic-read-the-name](basic-read-the-name.kav) | basic | positive | read as text; only whether it is empty is printed |
| n/a | inputs | | it takes no arguments |
| n/a | nest | | the value is private: a case may not print or combine it |
| n/a | chain | | the value is private: a case may not print or combine it |
| n/a | edges | | no argument to push to an edge |
| [misuse-needs-system](misuse-needs-system.kav) | misuse | negative | `uses Console` doesn't allow it |
| [recipes-name-for-a-log](recipes-name-for-a-log.kav) | recipes | positive | a log tag, "unknown" for an empty name; the real name is never printed |
| [stages-test-needs-uses.cases.toml](../stages-test-needs-uses.cases.toml), row `std.system.hostname` | stages | negative | `main` has every capability; a `test` block without `uses` is refused at check |
