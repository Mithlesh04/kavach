# std.http.not_modified

`http.not_modified(r, response) -> Response` gives `304 Not Modified` in place of `response` when `r`, a `GET` or a `HEAD`, already holds this version: its `if-none-match` names the `etag`, compared weakly, or without one, its `if-modified-since` is not before the `last-modified`. Otherwise it gives `response`. It needs no capability ([spec 14.11.8](../../../../docs/spec/14-standard-library/11-http/08-serving.md)).

| Case | Category | Check | About |
|---|---|---|---|
| [basic-the-second-time](basic-the-second-time.kav) | basic | positive | 200 with the page, then 304 with nothing |
| [forms-helpers-named-arguments.cases.toml](../forms-helpers-named-arguments.cases.toml), row `not_modified` | forms | positive, 1 row | every argument by name |
| [forms-helpers-named-by-use.cases.toml](../forms-helpers-named-by-use.cases.toml), row `not_modified` | forms | positive, 1 row | named alone after `use std.http.{…}` brings it in |
| [inputs.cases.toml](inputs.cases.toml) | inputs | positive, 6 rows | Asked with a tag, a weak tag, a date; a weak tag on the page |
| [types-helpers.cases.toml](../types-helpers.cases.toml), row `not_modified` | types | positive, 1 row | what goes in and what comes out, held in variables with their types written |
| [nest-helpers.cases.toml](../nest-helpers.cases.toml), row `not_modified` | nest | positive, 1 row | inside another call or expression |
| [chain-helpers.cases.toml](../chain-helpers.cases.toml), row `not_modified` | chain | positive, 1 row | its result feeds the next call |
| [places-helpers-in-a-test-block.cases.toml](../places-helpers-in-a-test-block.cases.toml), row `not_modified` | places | positive, 1 row | in a `test` block, checked with `assert` |
| [places-helpers-in-a-lambda.cases.toml](../places-helpers-in-a-lambda.cases.toml), row `not_modified` | places | positive, 1 row | inside a lambda that `map` runs on each item |
| [mix-helpers.cases.toml](../mix-helpers.cases.toml), row `statuses-counted-in-a-loop` | mix | positive, 1 row | with loops, `match`, records, unions and `Shared`, as each row says |
| [edges.cases.toml](edges.cases.toml) | edges | positive, 5 rows | `HEAD`, `PUT`, a status but 200, a page with no version |
| [edges-which-headers-stay](edges-which-headers-stay.kav) | edges | positive | `etag`, `cache-control` and a header of its own stay, the body's three go |
| [misuse-helpers.cases.toml](../misuse-helpers.cases.toml), row `not_modified` | misuse | negative, 1 row | refused when compiling |
| [recipes-a-tag-from-the-body](recipes-a-tag-from-the-body.kav) | recipes | positive | A client that polls downloads the list twice in four requests |
| n/a | fails | | it can't fail: it gives a `304` or the response it was given |
| n/a | stages | | no capability, and no `require` the compiler can check against a value known while compiling (7.7): it gives the same result at every stage |
| n/a | layout | | made by the tool from the other cases (format.md); no line break changes what the call means |
| [conformance: http-not-modified-answers-304](../../../conformance/14-standard-library/http-not-modified-answers-304.kav) | edges | conformance | a list of tags, `*`, dates equal, later and unreadable, a date left out beside a tag, `POST` |
