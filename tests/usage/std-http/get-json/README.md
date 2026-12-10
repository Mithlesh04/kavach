# std.http.get_json

`http.get_json<T>(url) -> T ! HttpError` sends `GET url` and decodes the response's JSON body into a `T` (`json.decode<T>`, 2.12), skipping fields `T` doesn't have. A status other than 2xx fails with `Status(code)`, a body that isn't the JSON of a `T` with `BadJson(error)`. It needs `Net` ([spec 14.11](../../../../docs/spec/14-standard-library/11-http/README.md)).

| Case | Category | Check | About |
|---|---|---|---|
| [basic-fetch-a-price](basic-fetch-a-price.kav) | basic | positive | A record from a server |
| [inputs.cases.toml](inputs.cases.toml) | inputs | positive, 5 rows | `Int`, `Bool`, `String`, `[Int]`, `Float` |
| [nest-length-in-print](nest-length-in-print.kav) | nest | positive | The list measured in place |
| [chain-filter-and-sum](chain-filter-and-sum.kav) | chain | positive | Filtered and summed |
| [edges-unknown-fields-are-skipped](edges-unknown-fields-are-skipped.kav) | edges | positive | A field the type lacks is skipped |
| [edges-missing-field-takes-default](edges-missing-field-takes-default.kav) | edges | positive | Defaults and `none` for missing fields |
| [misuse-result-of-another-type](misuse-result-of-another-type.kav) | misuse | negative | The result kept as another type |
| [recipes-convert-a-price-with-rates](recipes-convert-a-price-with-rates.kav) | recipes | positive | Today's rates fetched to show a price in two currencies |
| [recipes-which-services-are-down](recipes-which-services-are-down.kav) | recipes | positive | A status list filtered to the services that are down |
| [recipes-fall-back-to-cached-rates](recipes-fall-back-to-cached-rates.kav) | recipes | positive | `Status(code)` matched, and a cached value used |
| [conformance: http-json-calls-fail-on-any-status-but-2xx](../../../conformance/14-standard-library/http-json-calls-fail-on-any-status-but-2xx.kav) | fails | failure | Covered by conformance: `Status(code)` |
| [conformance: http-json-bodies-that-dont-fit-are-bad-json](../../../conformance/14-standard-library/http-json-bodies-that-dont-fit-are-bad-json.kav) | fails | failure | Covered by conformance: `BadJson` |
| [stages-test-needs-uses.cases.toml](../stages-test-needs-uses.cases.toml), row `std.http.get_json` | stages | negative | `main` has every capability; a `test` block without `uses` is refused at check |
| n/a | stages (fake network) | | the spec doesn't say what JSON the fake server's generated body holds, so the decoded result isn't fixed |
| n/a | layout | | made by the tool from the other cases (format.md); no line break changes what the call means |
| [forms-network-named-arguments.cases.toml](../forms-network-named-arguments.cases.toml), row `get_json` | forms | positive, 1 row | every argument by name, the options too |
| [forms-network-named-by-use.cases.toml](../forms-network-named-by-use.cases.toml), row `get_json` | forms | positive, 1 row | named alone after `use std.http.{…}` brings it in |
| [places-in-a-helper-with-uses-net.cases.toml](../places-in-a-helper-with-uses-net.cases.toml), row `get_json` | places | positive, 1 row | in a `pub fn` that says `uses Net` and passes its error on |
| [places-in-a-spawned-task.cases.toml](../places-in-a-spawned-task.cases.toml), row `get_json` | places | positive, 1 row | in a task of its own, its result from `wait` |
| [places-in-a-lambda.cases.toml](../places-in-a-lambda.cases.toml), row `get_json` | places | positive, 1 row | inside a lambda that `map` runs on each path |
| [mix-network-in-a-for-loop-with-match.cases.toml](../mix-network-in-a-for-loop-with-match.cases.toml), row `get_json` | mix | positive, 1 row | for each path in a `for` loop, with a `match` on the answer |
| [types.cases.toml](types.cases.toml) | types | positive, 9 rows | optional fields left out and `null`, nested records, lists, dicts, variants, base64 bytes, a float, `Int?` |
