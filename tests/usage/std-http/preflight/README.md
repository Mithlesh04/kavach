# std.http.preflight

`http.preflight(r, cors) -> Response?` answers a CORS preflight, an `OPTIONS` request with `origin` and `access-control-request-method`, with a `204` that allows what `cors` lists; any other request gets `none`, for the handler to answer. A `Cors` holds the `origins`, `methods`, `headers`, `expose`, `credentials` and `max_age`. It needs no capability ([spec 14.11.8](../../../../docs/spec/14-standard-library/11-http/08-serving.md)).

| Case | Category | Check | About |
|---|---|---|---|
| [basic-allow-one-site](basic-allow-one-site.kav) | basic | positive | A preflight from the one origin listed |
| [forms-helpers-named-arguments.cases.toml](../forms-helpers-named-arguments.cases.toml), row `preflight` | forms | positive, 1 row | every argument by name |
| [forms-helpers-named-by-use.cases.toml](../forms-helpers-named-by-use.cases.toml), row `preflight` | forms | positive, 1 row | named alone after `use std.http.{…}` brings it in |
| [inputs.cases.toml](inputs.cases.toml) | inputs | positive, 7 rows | Each field of a `Cors` that shows in the answer, given and left to its default |
| [inputs-the-authorization-header.cases.toml](inputs-the-authorization-header.cases.toml) | inputs | positive, 3 rows | `authorization` listed in `headers`: for one site, for any, with credentials too |
| [types-helpers.cases.toml](../types-helpers.cases.toml), row `preflight` | types | positive, 1 row | what goes in and what comes out, held in variables with their types written |
| [nest-helpers.cases.toml](../nest-helpers.cases.toml), row `preflight` | nest | positive, 1 row | inside another call or expression |
| [chain-helpers.cases.toml](../chain-helpers.cases.toml), row `preflight` | chain | positive, 1 row | its result feeds the next call |
| [places-helpers-in-a-test-block.cases.toml](../places-helpers-in-a-test-block.cases.toml), row `preflight` | places | positive, 1 row | in a `test` block, checked with `assert` |
| [places-helpers-in-a-lambda.cases.toml](../places-helpers-in-a-lambda.cases.toml), row `preflight` | places | positive, 1 row | inside a lambda that `map` runs on each item |
| [mix-helpers.cases.toml](../mix-helpers.cases.toml), row `an-answer-opened-with-if-let` | mix | positive, 1 row | with loops, `match`, records, unions and `Shared`, as each row says |
| [edges.cases.toml](edges.cases.toml) | edges | positive, 7 rows | Requests that aren't a preflight: `none`; any origin with `*`; an origin that differs by scheme or port |
| [misuse-helpers.cases.toml](../misuse-helpers.cases.toml), row `preflight` | misuse | negative, 1 row | refused when compiling |
| [recipes-an-api-for-two-apps](recipes-an-api-for-two-apps.kav) | recipes | positive | A `Cors` for each path, asked by two pages |
| n/a | fails | | it can't fail: what isn't allowed is a `204` that allows nothing |
| n/a | stages | | no capability, and no `require` the compiler can check against a value known while compiling (7.7): it gives the same result at every stage |
| n/a | layout | | made by the tool from the other cases (format.md); no line break changes what the call means |
| [conformance: http-cors-preflight-allows-what-is-listed](../../../conformance/14-standard-library/http-cors-preflight-allows-what-is-listed.kav) | edges | conformance | an origin, a method and a header that aren't listed, names of headers in any case |
