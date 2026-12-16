# std.http.parse_query

`http.parse_query(text) -> [Param] ! HttpError` gives the names and values in a query or a form's text, in order, a name given twice kept twice: split at each `&`, then at the first `=`, each `+` read as a space and each part percent-decoded. It fails as `http.percent_decode` does, and needs no capability ([spec 14.11.3](../../../../docs/spec/14-standard-library/11-http/03-forms-and-urls.md)).

| Case | Category | Check | About |
|---|---|---|---|
| [basic-a-search](basic-a-search.kav) | basic | positive | Two params, a `+` read as a space |
| [forms-more-named-arguments.cases.toml](../forms-more-named-arguments.cases.toml), row `parse_query` | forms | positive, 1 row | every argument by name |
| [forms-more-named-by-use.cases.toml](../forms-more-named-by-use.cases.toml), row `parse_query` | forms | positive, 1 row | named alone after `use std.http.{…}` brings it in |
| [inputs.cases.toml](inputs.cases.toml) | inputs | positive, 4 rows | A literal, a request's query, text `query_text` wrote, joined text |
| [types-more.cases.toml](../types-more.cases.toml), row `parse_query` | types | positive, 1 row | what goes in and what comes out, held in variables with their types written |
| [nest-more.cases.toml](../nest-more.cases.toml), row `parse_query` | nest | positive, 1 row | inside another call or expression |
| [chain-more.cases.toml](../chain-more.cases.toml), row `parse_query` | chain | positive, 1 row | its result feeds the next call |
| [places-more-in-a-test-block.cases.toml](../places-more-in-a-test-block.cases.toml), row `parse_query` | places | positive, 1 row | in a `test` block, checked with `assert` |
| [places-more-in-a-lambda.cases.toml](../places-more-in-a-lambda.cases.toml), row `parse_query` | places | positive, 1 row | inside a lambda that `map` runs on each item |
| [places-more-in-a-module-constant.cases.toml](../places-more-in-a-module-constant.cases.toml), row `parse_query` | places | positive, 1 row | working out a module constant before `main` |
| [mix-more.cases.toml](../mix-more.cases.toml), row `params-into-a-dict-of-lists` | mix | positive, 1 row | with loops, `match`, records, tasks and dicts, as each row says |
| [edges.cases.toml](edges.cases.toml) | edges | positive, 11 rows | Nothing, empty pieces, no `=`, an empty name, an `=` in a value, `+` and `%2B`, small hexadecimal digits, a name twice |
| [misuse-more.cases.toml](../misuse-more.cases.toml), row `parse_query` | misuse | negative, 1 row | refused when compiling |
| [fails.cases.toml](fails.cases.toml) | fails | failure, 5 rows | A `%` without two digits in a value and in a name, bytes that aren't UTF-8: `BadUrl` |
| [recipes-filters-with-defaults](recipes-filters-with-defaults.kav) | recipes | positive | A page with its default, each tag kept, 400 for a bad query |
| n/a | stages | | no capability, and a bad escape is an error value, not a contract: it gives the same result at every stage |
| n/a | layout | | made by the tool from the other cases (format.md); no line break changes what the call means |
