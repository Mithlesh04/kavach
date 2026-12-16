# std.http.set_cookie

`http.set_cookie(cookie) -> Header ! HttpError` writes a `Cookie` as a `set-cookie` header. Its defaults are the safe ones: `Secure`, `HttpOnly` and `SameSite=Lax`. It fails with `BadMessage` when the header would be wrong or browsers would refuse it. It needs no capability ([spec 14.11.8](../../../../docs/spec/14-standard-library/11-http/08-serving.md)).

| Case | Category | Check | About |
|---|---|---|---|
| [basic-safe-by-default](basic-safe-by-default.kav) | basic | positive | A name and a value, with every safe default |
| [forms-helpers-named-arguments.cases.toml](../forms-helpers-named-arguments.cases.toml), row `set_cookie` | forms | positive, 1 row | every argument by name |
| [forms-helpers-named-by-use.cases.toml](../forms-helpers-named-by-use.cases.toml), row `set_cookie` | forms | positive, 1 row | named alone after `use std.http.{…}` brings it in |
| [inputs.cases.toml](inputs.cases.toml) | inputs | positive, 8 rows | Each field of a `Cookie` given: `max_age`, `path`, `domain`, `secure`, `http_only`, `same_site`, `partitioned` |
| [types-helpers.cases.toml](../types-helpers.cases.toml), row `set_cookie` | types | positive, 1 row | what goes in and what comes out, held in variables with their types written |
| [nest-helpers.cases.toml](../nest-helpers.cases.toml), row `set_cookie` | nest | positive, 1 row | inside another call or expression |
| [chain-helpers.cases.toml](../chain-helpers.cases.toml), row `set_cookie` | chain | positive, 1 row | its result feeds the next call |
| [places-helpers-in-a-test-block.cases.toml](../places-helpers-in-a-test-block.cases.toml), row `set_cookie` | places | positive, 1 row | in a `test` block, checked with `assert` |
| [places-helpers-in-a-lambda.cases.toml](../places-helpers-in-a-lambda.cases.toml), row `set_cookie` | places | positive, 1 row | inside a lambda that `map` runs on each item |
| [places-helpers-in-a-module-constant.cases.toml](../places-helpers-in-a-module-constant.cases.toml), row `set_cookie` | places | positive, 1 row | working out a module constant before `main` |
| [mix-in-an-http3-header-block](mix-in-an-http3-header-block.kav) | mix | positive | Two cookies through `h3.encode` and `h3.decode` |
| [mix-helpers.cases.toml](../mix-helpers.cases.toml), row `a-record-that-makes-its-cookie` | mix | positive, 1 row | with loops, `match`, records, unions and `Shared`, as each row says |
| [edges.cases.toml](edges.cases.toml) | edges | positive, 4 rows | An empty value, an age of 0, an encoded value, the characters a value may hold |
| [misuse-helpers.cases.toml](../misuse-helpers.cases.toml), row `set_cookie` | misuse | negative, 1 row | refused when compiling |
| [fails.cases.toml](fails.cases.toml) | fails | failure, 14 rows | A name that isn't a token, a value a cookie can't hold, a `;` in a path or domain, `SameSite` and `Partitioned` browsers refuse: `BadMessage` |
| [recipes-sign-in-and-out](recipes-sign-in-and-out.kav) | recipes | positive | A session cookie set, sent back, then deleted |
| n/a | stages | | no capability, and a wrong cookie is an error value, not a contract: it gives the same result at every stage |
| n/a | layout | | made by the tool from the other cases (format.md); no line break changes what the call means |
