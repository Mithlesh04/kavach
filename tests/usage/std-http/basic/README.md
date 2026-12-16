# std.http.basic

`http.basic(user, password) -> Header` builds an `authorization: Basic …` header, the user and the password joined with `:` in base64 (RFC 7617). `user` holds no `:`, a `require`. It needs no capability ([spec 14.11.11](../../../../docs/spec/14-standard-library/11-http/11-around-a-request.md)). Every user and password here is made up.

| Case | Category | Check | About |
|---|---|---|---|
| [basic-a-user-and-a-password](basic-a-user-and-a-password.kav) | basic | positive | The header's name and value |
| [forms-more-named-arguments.cases.toml](../forms-more-named-arguments.cases.toml), row `basic` | forms | positive, 1 row | every argument by name |
| [forms-more-named-by-use.cases.toml](../forms-more-named-by-use.cases.toml), row `basic` | forms | positive, 1 row | named alone after `use std.http.{…}` brings it in |
| [inputs.cases.toml](inputs.cases.toml) | inputs | positive, 5 rows | Text made while running, a secret, a record's field, a password made public with `reveal`, joined text |
| [inputs-a-secret-password](inputs-a-secret-password.kav) | inputs | positive | a secret password, hidden in the header it gives |
| [types-more.cases.toml](../types-more.cases.toml), row `basic` | types | positive, 1 row | what goes in and what comes out, held in variables with their types written |
| [nest-more.cases.toml](../nest-more.cases.toml), row `basic` | nest | positive, 1 row | inside another call or expression |
| [chain-more.cases.toml](../chain-more.cases.toml), row `basic` | chain | positive, 1 row | its result feeds the next call |
| [places-more-in-a-test-block.cases.toml](../places-more-in-a-test-block.cases.toml), row `basic` | places | positive, 1 row | in a `test` block, checked with `assert` |
| [places-more-in-a-lambda.cases.toml](../places-more-in-a-lambda.cases.toml), row `basic` | places | positive, 1 row | inside a lambda that `map` runs on each item |
| [places-more-in-a-module-constant.cases.toml](../places-more-in-a-module-constant.cases.toml), row `basic` | places | positive, 1 row | working out a module constant before `main` |
| [mix-more.cases.toml](../mix-more.cases.toml), row `a-login-as-a-union` | mix | positive, 1 row | with loops, `match`, records, tasks and dicts, as each row says |
| [edges.cases.toml](edges.cases.toml) | edges | positive, 4 rows | An empty password, an empty user, colons in the password, three-byte characters |
| [misuse-more.cases.toml](../misuse-more.cases.toml), row `basic` | misuse | negative, 1 row | refused when compiling |
| [fails-a-colon-in-the-user](fails-a-colon-in-the-user.kav) | fails | failure | A user with a `:`, passed in as a parameter: a panic |
| [recipes-a-page-behind-a-password](recipes-a-page-behind-a-password.kav) | recipes | positive | 401 without the right password, 200 with it |
| [stages-a-known-user-with-a-colon](stages-a-known-user-with-a-colon.kav) | stages | negative | The same user written in the call: refused when compiling |
| n/a | layout | | made by the tool from the other cases (format.md); no line break changes what the call means |
