# std.system.user

`system.user() -> User` gives the user this program runs as: `User(name:, home:, admin:)`, `admin` whether it runs with administrator or root rights now. It needs `System` ([spec 14.25](../../../../docs/spec/14-standard-library/25-system.md#programs-ports-and-users)). The name and home folder are private, so no case prints them.

| Case | Category | Check | About |
|---|---|---|---|
| [basic-am-i-admin](basic-am-i-admin.kav) | basic | positive | read with its type written out |
| n/a | inputs | | it takes no arguments |
| n/a | nest | | the values are private: a case may not print or combine them |
| n/a | chain | | the values are private: a case may not print or combine them |
| n/a | edges | | no argument to push to an edge |
| [misuse-no-password-field](misuse-no-password-field.kav) | misuse | negative | a `User` has no `password` |
| [misuse-needs-system](misuse-needs-system.kav) | misuse | negative | a `pub fn` without `uses` |
| [recipes-refuse-to-run-as-admin](recipes-refuse-to-run-as-admin.kav) | recipes | positive | a server refuses admin rights; the real user is never printed |
| [stages-test-needs-uses.cases.toml](../stages-test-needs-uses.cases.toml), row `std.system.user` | stages | negative | `main` has every capability; a `test` block without `uses` is refused at check |
