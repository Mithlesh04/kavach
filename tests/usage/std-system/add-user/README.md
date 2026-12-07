# std.system.add_user

`system.add_user(name, password, admin: false) ! SystemError` makes a user account; `password` may be a secret (8.7). A name is 1 to 20 ASCII letters, digits, `_`, `-` and `.`, the first a letter or `_`; any other name, and a password holding a line break or a NUL, fails with `Failed` before anything changes. It needs `System.critical.write` ([spec 14.25](../../../../docs/spec/14-standard-library/25-system.md#programs-ports-and-users)).

Cases never make a user. Only names the spec refuses are run, and each also holds a character Linux's and Windows' own tools refuse, so even a broken check could make no user. They print only the variant, as the spec gives no reason text. A name of 21 plain characters, and a password with a line break, are left out: a broken check would make a user with them (see the group README's open questions).

| Case | Category | Check | About |
|---|---|---|---|
| n/a | basic | | a user made would change the machine |
| n/a | inputs | | a user made would change the machine |
| n/a | nest | | it gives nothing to use inside another expression |
| n/a | chain | | it gives nothing to chain |
| n/a | edges | | a name of 20 or 21 plain characters would make a user if the check broke; the conformance test below refuses 21 characters with `*` in them |
| [misuse-read-is-not-write](misuse-read-is-not-write.kav) | misuse | negative | `System.critical.read` doesn't cover it |
| [misuse-admin-is-a-bool](misuse-admin-is-a-bool.kav) | misuse | negative | `admin: "yes"` |
| [fails.cases.toml](fails.cases.toml) | fails | failure, 5 rows | names the spec refuses |
| [conformance: system-a-new-user-name-is-plain](../../../conformance/14-standard-library/system-a-new-user-name-is-plain.kav) | fails | failure | more names refused, and the reason text |
| n/a | recipes | | a user made would change the machine |
| [stages-test-needs-uses.cases.toml](../stages-test-needs-uses.cases.toml), row `std.system.add_user` | stages | negative | `main` has every capability; a `test` block without `uses` is refused at check |
