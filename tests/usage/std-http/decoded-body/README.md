# std.http.decoded_body

`http.decoded_body(r, most: Int = 10_000_000) -> Bytes ! HttpError` gives a request's body decoded by its `content-encoding`: `gzip` (or `x-gzip`), `deflate`, `br` or `zstd`, several of them last first, and the body as it came when there is none or `identity`. Past `most` decoded bytes it fails with `TooLarge(field: "most", limit: most)`, and with `BadMessage` for a coding it doesn't know or a body that isn't in its coding ([spec 14.11.8](../../../../docs/spec/14-standard-library/11-http/08-serving.md)). Most cases give it a request made by hand, so they need no network.

| Case | Category | Check | About |
|---|---|---|---|
| [basic-a-gzip-body](basic-a-gzip-body.kav) | basic | positive | A gzip body decoded |
| [forms-helpers-named-arguments.cases.toml](../forms-helpers-named-arguments.cases.toml), row `decoded_body` | forms | positive, 1 row | every argument by name |
| [forms-helpers-named-by-use.cases.toml](../forms-helpers-named-by-use.cases.toml), row `decoded_body` | forms | positive, 1 row | named alone after `use std.http.{…}` brings it in |
| [inputs.cases.toml](inputs.cases.toml) | inputs | positive, 8 rows | Each coding it reads, `identity`, none, two codings |
| [types-helpers.cases.toml](../types-helpers.cases.toml), row `decoded_body` | types | positive, 1 row | what goes in and what comes out, held in variables with their types written |
| [nest-helpers.cases.toml](../nest-helpers.cases.toml), row `decoded_body` | nest | positive, 1 row | inside another call or expression |
| [chain-helpers.cases.toml](../chain-helpers.cases.toml), row `decoded_body` | chain | positive, 1 row | its result feeds the next call |
| [places-helpers-in-a-test-block.cases.toml](../places-helpers-in-a-test-block.cases.toml), row `decoded_body` | places | positive, 1 row | in a `test` block, checked with `assert` |
| [places-helpers-in-a-lambda.cases.toml](../places-helpers-in-a-lambda.cases.toml), row `decoded_body` | places | positive, 1 row | inside a lambda that `map` runs on each item |
| [mix-helpers.cases.toml](../mix-helpers.cases.toml), row `bodies-decoded-in-tasks` | mix | positive, 1 row | with loops, `match`, records, unions and `Shared`, as each row says |
| [edges.cases.toml](edges.cases.toml) | edges | positive, 2 rows | Bodies of exactly `most` bytes, plain and compressed |
| [misuse-helpers.cases.toml](../misuse-helpers.cases.toml), row `decoded_body` | misuse | negative, 1 row | refused when compiling |
| [fails.cases.toml](fails.cases.toml) | fails | failure, 5 rows | One byte past `most`, a small body that expands past it, an unknown coding, a body not in its coding |
| [recipes-take-compressed-readings](recipes-take-compressed-readings.kav) | recipes | positive | A handler that answers 200, 413 and 400 |
| [stages-helpers-test-needs-uses.cases.toml](../stages-helpers-test-needs-uses.cases.toml), row `decoded_body` | stages | negative, 1 row | `main` has every capability; a `test` block without `uses` is refused at check |
| n/a | layout | | made by the tool from the other cases (format.md); no line break changes what the call means |
