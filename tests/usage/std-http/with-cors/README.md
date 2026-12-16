# std.http.with_cors

`http.with_cors(r, cors, response) -> Response` adds to `response` what lets the page that asked read it, when `r`'s `origin` is listed in `cors`: `access-control-allow-origin`, and with the fields that ask for them, `access-control-allow-credentials: true` and `access-control-expose-headers`. It always says `vary: origin`. It needs no capability ([spec 14.11.8](../../../../docs/spec/14-standard-library/11-http/08-serving.md)).

| Case | Category | Check | About |
|---|---|---|---|
| [basic-one-origin](basic-one-origin.kav) | basic | positive | The origin listed, and `vary: origin` |
| [forms-helpers-named-arguments.cases.toml](../forms-helpers-named-arguments.cases.toml), row `with_cors` | forms | positive, 1 row | every argument by name |
| [forms-helpers-named-by-use.cases.toml](../forms-helpers-named-by-use.cases.toml), row `with_cors` | forms | positive, 1 row | named alone after `use std.http.{…}` brings it in |
| [inputs.cases.toml](inputs.cases.toml) | inputs | positive, 6 rows | A `Cors` with credentials, with headers to expose, with several origins, with any |
| [types-helpers.cases.toml](../types-helpers.cases.toml), row `with_cors` | types | positive, 1 row | what goes in and what comes out, held in variables with their types written |
| [nest-helpers.cases.toml](../nest-helpers.cases.toml), row `with_cors` | nest | positive, 1 row | inside another call or expression |
| [chain-helpers.cases.toml](../chain-helpers.cases.toml), row `with_cors` | chain | positive, 1 row | its result feeds the next call |
| [places-helpers-in-a-test-block.cases.toml](../places-helpers-in-a-test-block.cases.toml), row `with_cors` | places | positive, 1 row | in a `test` block, checked with `assert` |
| [places-helpers-in-a-lambda.cases.toml](../places-helpers-in-a-lambda.cases.toml), row `with_cors` | places | positive, 1 row | inside a lambda that `map` runs on each item |
| [mix-helpers.cases.toml](../mix-helpers.cases.toml), row `a-filter-keeps-the-allowed` | mix | positive, 1 row | with loops, `match`, records, unions and `Shared`, as each row says |
| [edges.cases.toml](edges.cases.toml) | edges | positive, 4 rows | No origin, another one, the same over plain HTTP; an error answer |
| [edges-how-origins-compare.cases.toml](edges-how-origins-compare.cases.toml) | edges | positive, 13 rows | letter by letter: port, scheme, capitals, a longer host, an IPv6 host; `null` listed, not listed, with `*` |
| [misuse-helpers.cases.toml](../misuse-helpers.cases.toml), row `with_cors` | misuse | negative, 1 row | refused when compiling |
| [misuse-known-origins.cases.toml](misuse-known-origins.cases.toml) | misuse | negative, 12 rows | credentials with `*` or `null`; an origin no browser sends: a slash, a path, capitals, its own port, a pattern, no scheme |
| [fails-origins-read-while-running.cases.toml](fails-origins-read-while-running.cases.toml) | fails | failure, 5 rows | the same from settings read while running: a panic where the `Cors` is made |
| [recipes-public-prices-private-orders](recipes-public-prices-private-orders.kav) | recipes | positive | `*` for the prices, one origin with credentials for the orders |
| [recipes-a-page-opened-from-the-disk](recipes-a-page-opened-from-the-disk.kav) | recipes | positive | the origin `null` with a token in `authorization`, in place of credentials |
| n/a | stages | | a `Cors` known to be wrong is refused when compiling, in misuse-known-origins, and one made from settings panics, in fails-origins-read-while-running; a right one gives the same result at every stage |
| n/a | layout | | made by the tool from the other cases (format.md); no line break changes what the call means |
