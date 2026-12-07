# std.system.users

`system.users() -> [Account]` lists every account a person logs in with: `Account(name:, full_name:, admin:)`. It needs `System.critical.read` ([spec 14.25](../../../../docs/spec/14-standard-library/25-system.md#programs-ports-and-users)). Account names are private, so cases print only a check of the list's shape.

| Case | Category | Check | About |
|---|---|---|---|
| [basic-count-accounts](basic-count-accounts.kav) | basic | positive | the admins are a part of the list |
| n/a | inputs | | it takes no arguments |
| n/a | nest | | the list is private: a case may not print or combine it |
| n/a | chain | | the list is private: a case may not print or combine it |
| n/a | edges | | no argument to push to an edge |
| [misuse-system-is-not-enough](misuse-system-is-not-enough.kav) | misuse | negative | `uses System` doesn't cover it |
| [recipes-list-the-admins](recipes-list-the-admins.kav) | recipes | positive | an audit of admin accounts, on accounts written in the case |
| [stages-test-needs-uses.cases.toml](../stages-test-needs-uses.cases.toml), row `std.system.users` | stages | negative | `main` has every capability; a `test` block without `uses` is refused at check |
