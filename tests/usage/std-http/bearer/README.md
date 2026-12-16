# std.http.bearer

`http.bearer(token) -> Header` builds an `authorization: Bearer …` header (RFC 6750). `token` takes a secret (8.7), and a printed header shows `<secret>` in its place. It needs no capability ([spec 14.11.11](../../../../docs/spec/14-standard-library/11-http/11-around-a-request.md)). Every token here is made up.

| Case | Category | Check | About |
|---|---|---|---|
| [basic-a-token](basic-a-token.kav) | basic | positive | The header's name and value |
| [forms-more-named-arguments.cases.toml](../forms-more-named-arguments.cases.toml), row `bearer` | forms | positive, 1 row | every argument by name |
| [forms-more-named-by-use.cases.toml](../forms-more-named-by-use.cases.toml), row `bearer` | forms | positive, 1 row | named alone after `use std.http.{…}` brings it in |
| [inputs.cases.toml](inputs.cases.toml) | inputs | positive, 4 rows | A secret from the environment, as it is and made public with `reveal`, a variable, joined text |
| [inputs-a-token-from-the-environment](inputs-a-token-from-the-environment.kav) | inputs | positive | a token from the environment, hidden wherever the header is shown |
| [types-more.cases.toml](../types-more.cases.toml), row `bearer` | types | positive, 1 row | what goes in and what comes out, held in variables with their types written |
| [nest-more.cases.toml](../nest-more.cases.toml), row `bearer` | nest | positive, 1 row | inside another call or expression |
| [chain-more.cases.toml](../chain-more.cases.toml), row `bearer` | chain | positive, 1 row | its result feeds the next call |
| [places-more-in-a-test-block.cases.toml](../places-more-in-a-test-block.cases.toml), row `bearer` | places | positive, 1 row | in a `test` block, checked with `assert` |
| [places-more-in-a-lambda.cases.toml](../places-more-in-a-lambda.cases.toml), row `bearer` | places | positive, 1 row | inside a lambda that `map` runs on each item |
| [places-more-in-a-module-constant.cases.toml](../places-more-in-a-module-constant.cases.toml), row `bearer` | places | positive, 1 row | working out a module constant before `main` |
| [mix-more.cases.toml](../mix-more.cases.toml), row `a-token-for-each-shop` | mix | positive, 1 row | with loops, `match`, records, tasks and dicts, as each row says |
| [mix-a-token-kept-in-a-secret-parameter](mix-a-token-kept-in-a-secret-parameter.kav) | mix | positive | a request's token handed on as a secret parameter, compared and not printed |
| [edges-a-token-with-dots-and-signs](edges-a-token-with-dots-and-signs.kav) | edges | positive | A token of three parts, unchanged |
| [misuse-more.cases.toml](../misuse-more.cases.toml), row `bearer` | misuse | negative, 1 row | refused when compiling |
| [recipes-a-service-that-checks-tokens](recipes-a-service-that-checks-tokens.kav) | recipes | positive | Two tokens known, another and none refused |
| n/a | fails | | the spec names no failure: it builds a header from any text |
| n/a | stages | | no capability, and no `require` the compiler can check against a value known while compiling (7.7): it gives the same result at every stage |
| n/a | layout | | made by the tool from the other cases (format.md); no line break changes what the call means |
