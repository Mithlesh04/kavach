# std.http.cache_control

`http.cache_control(c) -> Header` writes a `CacheControl` as a `cache-control` header: each field that is set, in the order of the type's fields, and `no-cache` when none is. It needs no capability ([spec 14.11.8](../../../../docs/spec/14-standard-library/11-http/08-serving.md)).

| Case | Category | Check | About |
|---|---|---|---|
| [basic-fresh-for-a-day](basic-fresh-for-a-day.kav) | basic | positive | `max_age` and `public` |
| [forms-helpers-named-arguments.cases.toml](../forms-helpers-named-arguments.cases.toml), row `cache_control` | forms | positive, 1 row | every argument by name |
| [forms-helpers-named-by-use.cases.toml](../forms-helpers-named-by-use.cases.toml), row `cache_control` | forms | positive, 1 row | named alone after `use std.http.{…}` brings it in |
| [inputs.cases.toml](inputs.cases.toml) | inputs | positive, 7 rows | Each field alone, as its word |
| [types-helpers.cases.toml](../types-helpers.cases.toml), row `cache_control` | types | positive, 1 row | what goes in and what comes out, held in variables with their types written |
| [nest-helpers.cases.toml](../nest-helpers.cases.toml), row `cache_control` | nest | positive, 1 row | inside another call or expression |
| [chain-helpers.cases.toml](../chain-helpers.cases.toml), row `cache_control` | chain | positive, 1 row | its result feeds the next call |
| [places-helpers-in-a-test-block.cases.toml](../places-helpers-in-a-test-block.cases.toml), row `cache_control` | places | positive, 1 row | in a `test` block, checked with `assert` |
| [places-helpers-in-a-lambda.cases.toml](../places-helpers-in-a-lambda.cases.toml), row `cache_control` | places | positive, 1 row | inside a lambda that `map` runs on each item |
| [places-helpers-in-a-module-constant.cases.toml](../places-helpers-in-a-module-constant.cases.toml), row `cache_control` | places | positive, 1 row | working out a module constant before `main` |
| [mix-helpers.cases.toml](../mix-helpers.cases.toml), row `a-rule-changed-with-with` | mix | positive, 1 row | with loops, `match`, records, unions and `Shared`, as each row says |
| [edges.cases.toml](edges.cases.toml) | edges | positive, 5 rows | Nothing set, every field `false`, an age of 0, every field set, fields given in another order |
| [misuse-helpers.cases.toml](../misuse-helpers.cases.toml), row `cache_control` | misuse | negative, 1 row | refused when compiling |
| [recipes-a-rule-for-each-kind-of-page](recipes-a-rule-for-each-kind-of-page.kav) | recipes | positive | Hashed files, pages and an account page, each with its own header |
| n/a | fails | | every `CacheControl` has a header: it can't fail |
| n/a | stages | | no capability, and no `require` the compiler can check against a value known while compiling (7.7): it gives the same result at every stage |
| n/a | layout | | made by the tool from the other cases (format.md); no line break changes what the call means |
