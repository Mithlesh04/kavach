# std.system.users

`system.users() -> [Account]` lists every account a person logs in with: `Account(name:, full_name:, admin:)`. It needs `System.critical.read` ([spec 14.25](../../../../docs/spec/14-standard-library/25-system.md#programs-ports-and-users)). Account names are private, so cases print only a check of the list's shape.

| Case | Category | Check | About |
|---|---|---|---|
| [basic-count-accounts](basic-count-accounts.kav) | basic | positive | the admins are a part of the list |
| n/a | forms | | it takes no arguments: one way to call it |
| n/a | layout | | made by the tool from the other cases (format.md); no line break changes what the call means |
| n/a | inputs | | it takes no arguments |
| n/a | types | | it takes nothing and gives a value of one fixed type; it has no type parameter |
| n/a | nest | | the list is private: a case may not print or combine it |
| n/a | chain | | the list is private: a case may not print or combine it |
| [places-in-a-spawned-task.cases.toml](../places-in-a-spawned-task.cases.toml) | places | positive, 1 row | read in a helper a spawned task runs: row `users` |
| [mix-in-a-record.cases.toml](../mix-in-a-record.cases.toml) | mix | positive, 1 row | checked into an anonymous record's field: row `users` |
| n/a | edges | | no argument to push to an edge |
| [misuse-system-is-not-enough](misuse-system-is-not-enough.kav) | misuse | negative | `uses System` doesn't cover it |
| n/a | fails | | nothing here fails: what a system doesn't say comes back as `""`, 0 or an empty list (14.25) |
| [recipes-list-the-admins](recipes-list-the-admins.kav) | recipes | positive | an audit of admin accounts, on accounts written in the case |
| [stages-test-needs-uses.cases.toml](../stages-test-needs-uses.cases.toml), row `std.system.users` | stages | negative | `main` has every capability; a `test` block without `uses` is refused at check |
