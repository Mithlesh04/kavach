# std.http.form_fields

`http.form_fields(r) -> [Param] ! HttpError` reads a plain form a server was sent: an `application/x-www-form-urlencoded` body, from `r.body` or `r.read_body()` alike, split by `http.parse_query`. A body of another type, one that isn't UTF-8, or a `%` without two hexadecimal digits fails with `BadMessage` ([spec 14.11.3](../../../../docs/spec/14-standard-library/11-http/03-forms-and-urls.md)). Most cases give it a request made by hand, as a test of a handler does, so they need no network.

| Case | Category | Check | About |
|---|---|---|---|
| [basic-read-an-order](basic-read-an-order.kav) | basic | positive | Two fields from a request made by hand |
| [forms-helpers-named-arguments.cases.toml](../forms-helpers-named-arguments.cases.toml), row `form_fields` | forms | positive, 1 row | every argument by name |
| [forms-helpers-named-by-use.cases.toml](../forms-helpers-named-by-use.cases.toml), row `form_fields` | forms | positive, 1 row | named alone after `use std.http.{…}` brings it in |
| [inputs-a-body-past-the-buffer](inputs-a-body-past-the-buffer.kav) | inputs | positive | A body past `buffered_body`, read from the connection |
| [inputs-a-form-over-http2](inputs-a-form-over-http2.kav) | inputs | positive | The body of an HTTP/2 request |
| [types-helpers.cases.toml](../types-helpers.cases.toml), row `form_fields` | types | positive, 1 row | what goes in and what comes out, held in variables with their types written |
| [nest-helpers.cases.toml](../nest-helpers.cases.toml), row `form_fields` | nest | positive, 1 row | inside another call or expression |
| [chain-helpers.cases.toml](../chain-helpers.cases.toml), row `form_fields` | chain | positive, 1 row | its result feeds the next call |
| [places-helpers-in-a-test-block.cases.toml](../places-helpers-in-a-test-block.cases.toml), row `form_fields` | places | positive, 1 row | in a `test` block, checked with `assert` |
| [places-helpers-in-a-lambda.cases.toml](../places-helpers-in-a-lambda.cases.toml), row `form_fields` | places | positive, 1 row | inside a lambda that `map` runs on each item |
| [mix-helpers.cases.toml](../mix-helpers.cases.toml), row `a-form-into-a-record` | mix | positive, 1 row | with loops, `match`, records, unions and `Shared`, as each row says |
| [edges.cases.toml](edges.cases.toml) | edges | positive, 6 rows | An empty body, a plus, percent escapes, no `=`, two `&`, an `=` in a value, a name twice |
| [edges-an-empty-body](edges-an-empty-body.kav) | edges | positive | No fields for an empty body |
| [misuse-helpers.cases.toml](../misuse-helpers.cases.toml), row `form_fields` | misuse | negative, 1 row | refused when compiling |
| [fails.cases.toml](fails.cases.toml) | fails | failure, 5 rows | Another type, bytes that aren't UTF-8, a `%` without two digits: `BadMessage` |
| [recipes-name-every-missing-field](recipes-name-every-missing-field.kav) | recipes | positive | A sign-up form: 400 naming each field missing or empty |
| n/a | stages | | left open: whether a test without `uses Net` may call it: the spec says only that `form`'s reading needs `Net` |
| n/a | layout | | made by the tool from the other cases (format.md); no line break changes what the call means |
