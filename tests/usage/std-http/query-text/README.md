# std.http.query_text

`http.query_text(params: [Param]) -> String` writes a query: `name=value` joined with `&`, each name and value percent-encoded with `http.percent_encode`. It needs no capability ([spec 14.11.3](../../../../docs/spec/14-standard-library/11-http/03-forms-and-urls.md)).

| Case | Category | Check | About |
|---|---|---|---|
| [basic-two-params](basic-two-params.kav) | basic | positive | A name and value each, joined with `&` |
| [forms-helpers-named-arguments.cases.toml](../forms-helpers-named-arguments.cases.toml), row `query_text` | forms | positive, 1 row | every argument by name |
| [forms-helpers-named-by-use.cases.toml](../forms-helpers-named-by-use.cases.toml), row `query_text` | forms | positive, 1 row | named alone after `use std.http.{…}` brings it in |
| [inputs.cases.toml](inputs.cases.toml) | inputs | positive, 5 rows | A literal, a variable, a call's result, a mapped list, a slice |
| [types-helpers.cases.toml](../types-helpers.cases.toml), row `query_text` | types | positive, 1 row | what goes in and what comes out, held in variables with their types written |
| [nest-helpers.cases.toml](../nest-helpers.cases.toml), row `query_text` | nest | positive, 1 row | inside another call or expression |
| [chain-helpers.cases.toml](../chain-helpers.cases.toml), row `query_text` | chain | positive, 1 row | its result feeds the next call |
| [places-helpers-in-a-test-block.cases.toml](../places-helpers-in-a-test-block.cases.toml), row `query_text` | places | positive, 1 row | in a `test` block, checked with `assert` |
| [places-helpers-in-a-lambda.cases.toml](../places-helpers-in-a-lambda.cases.toml), row `query_text` | places | positive, 1 row | inside a lambda that `map` runs on each item |
| [places-helpers-in-a-module-constant.cases.toml](../places-helpers-in-a-module-constant.cases.toml), row `query_text` | places | positive, 1 row | working out a module constant before `main` |
| [mix-helpers.cases.toml](../mix-helpers.cases.toml), row `a-dict-as-a-query` | mix | positive, 1 row | with loops, `match`, records, unions and `Shared`, as each row says |
| [edges.cases.toml](edges.cases.toml) | edges | positive, 7 rows | No params, an empty value, separators, a plus, a name twice, three-byte characters, only unreserved characters |
| [misuse-helpers.cases.toml](../misuse-helpers.cases.toml), row `query_text` | misuse | negative, 1 row | refused when compiling |
| [recipes-links-to-the-next-pages](recipes-links-to-the-next-pages.kav) | recipes | positive | A page number replaced in a query, the rest kept |
| n/a | fails | | `query_text` can't fail: every name and value has an encoding |
| n/a | stages | | no capability, and no `require` the compiler can check against a value known while compiling (7.7): it gives the same result at every stage |
| n/a | layout | | made by the tool from the other cases (format.md); no line break changes what the call means |
