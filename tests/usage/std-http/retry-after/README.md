# std.http.retry_after

`http.retry_after(value, now) -> Duration?` reads a `retry-after` header's `value`: a number of seconds, or an HTTP date and the wait until then from `now` (milliseconds since 1970), no less than nothing. Anything else gives `none`. It needs no capability ([spec 14.11.11](../../../../docs/spec/14-standard-library/11-http/11-around-a-request.md)).

| Case | Category | Check | About |
|---|---|---|---|
| [basic-seconds-to-wait](basic-seconds-to-wait.kav) | basic | positive | `120` is two minutes |
| [forms-helpers-named-arguments.cases.toml](../forms-helpers-named-arguments.cases.toml), row `retry_after` | forms | positive, 1 row | every argument by name |
| [forms-helpers-named-by-use.cases.toml](../forms-helpers-named-by-use.cases.toml), row `retry_after` | forms | positive, 1 row | named alone after `use std.http.{…}` brings it in |
| [inputs.cases.toml](inputs.cases.toml) | inputs | positive, 4 rows | A literal, a header or its default, a number in a template, a date `http.date` wrote |
| [types-helpers.cases.toml](../types-helpers.cases.toml), row `retry_after` | types | positive, 1 row | what goes in and what comes out, held in variables with their types written |
| [nest-helpers.cases.toml](../nest-helpers.cases.toml), row `retry_after` | nest | positive, 1 row | inside another call or expression |
| [chain-helpers.cases.toml](../chain-helpers.cases.toml), row `retry_after` | chain | positive, 1 row | its result feeds the next call |
| [places-helpers-in-a-test-block.cases.toml](../places-helpers-in-a-test-block.cases.toml), row `retry_after` | places | positive, 1 row | in a `test` block, checked with `assert` |
| [places-helpers-in-a-lambda.cases.toml](../places-helpers-in-a-lambda.cases.toml), row `retry_after` | places | positive, 1 row | inside a lambda that `map` runs on each item |
| [places-helpers-in-a-module-constant.cases.toml](../places-helpers-in-a-module-constant.cases.toml), row `retry_after` | places | positive, 1 row | working out a module constant before `main` |
| [mix-helpers.cases.toml](../mix-helpers.cases.toml), row `a-wait-matched-with-guards` | mix | positive, 1 row | with loops, `match`, records, unions and `Shared`, as each row says |
| [edges.cases.toml](edges.cases.toml) | edges | positive, 11 rows | 0 seconds; a date ahead, now and past; text that is neither |
| [misuse-helpers.cases.toml](../misuse-helpers.cases.toml), row `retry_after` | misuse | negative, 1 row | refused when compiling |
| [recipes-tell-a-person-when-to-come-back](recipes-tell-a-person-when-to-come-back.kav) | recipes | positive | Seconds, a date and a word, each turned into a message |
| n/a | fails | | a value it can't read is `none`, not an error: the edges table |
| n/a | stages | | no capability, and no `require` the compiler can check against a value known while compiling (7.7): it gives the same result at every stage |
| n/a | layout | | made by the tool from the other cases (format.md); no line break changes what the call means |
