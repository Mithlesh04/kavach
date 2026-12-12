# std.system.add_user

`system.add_user(name, password, admin: false) ! SystemError` makes a user account; `password` may be a secret (8.7). A name is 1 to 20 ASCII letters, digits, `_`, `-` and `.`, the first a letter or `_`; any other name, and a password holding a line break or a NUL, fails with `Failed` before anything changes. It needs `System.critical.write` ([spec 14.25](../../../../docs/spec/14-standard-library/25-system.md#programs-ports-and-users)).

Cases never run `add_user`: they are only checked, as even a name the spec refuses would make a user if the check broke. The refusals are checked by the conformance test below (see the group README's open questions).

| Case | Category | Check | About |
|---|---|---|---|
| n/a | basic | | a user made would change the machine |
| [forms-check-only.cases.toml](../forms-check-only.cases.toml) | forms | positive, 1 row | every argument by name, checked only: row `add_user` |
| n/a | layout | | made by the tool from the other cases (format.md); no line break changes what the call means |
| n/a | inputs | | a user made would change the machine |
| n/a | types | | it takes plain values of fixed types; it has no type parameter |
| n/a | nest | | it gives nothing to use inside another expression |
| n/a | chain | | it gives nothing to chain |
| [places-check-only.cases.toml](../places-check-only.cases.toml) | places | positive, 1 row | in a helper that lists `System.critical.write`, checked only: row `add_user` |
| [mix-check-only.cases.toml](../mix-check-only.cases.toml) | mix | positive, 1 row | with a `for` loop, an `if` or a `match` on its error, checked only: row `add_user` |
| n/a | edges | | a name of 20 or 21 plain characters would make a user if the check broke; the conformance test below refuses 21 characters with `*` in them |
| [misuse-read-is-not-write](misuse-read-is-not-write.kav) | misuse | negative | `System.critical.read` doesn't cover it |
| [misuse-admin-is-a-bool](misuse-admin-is-a-bool.kav) | misuse | negative | `admin: "yes"` |
| [conformance: system-a-new-user-name-is-plain](../../../conformance/14-standard-library/system-a-new-user-name-is-plain.kav) | fails | failure | names refused, and the reason text |
| n/a | recipes | | a user made would change the machine |
| [stages-test-needs-uses.cases.toml](../stages-test-needs-uses.cases.toml), row `std.system.add_user` | stages | negative | `main` has every capability; a `test` block without `uses` is refused at check |
