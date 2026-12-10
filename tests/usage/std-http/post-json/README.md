# std.http.post_json

`http.post_json<T>(url, body) -> T ! HttpError` sends `POST url` with the `Json` value `body` (`content-type: application/json`) and decodes the JSON answer into a `T`. A status other than 2xx fails with `Status(code)`, an answer that isn't the JSON of a `T` with `BadJson(error)`. It needs `Net` ([spec 14.11](../../../../docs/spec/14-standard-library/11-http/README.md)).

| Case | Category | Check | About |
|---|---|---|---|
| [basic-place-an-order](basic-place-an-order.kav) | basic | positive | A record out, another back |
| [inputs.cases.toml](inputs.cases.toml) | inputs | positive, 3 rows | A list literal, `json.of` of a list, parsed text |
| [nest-in-a-template](nest-in-a-template.kav) | nest | positive | The answer inside a template |
| [chain-answer-sorted](chain-answer-sorted.kav) | chain | positive | The answer sorted and joined |
| [edges-unicode-round-trip](edges-unicode-round-trip.kav) | edges | positive | Text past ASCII with quotes, an empty list |
| [misuse-without-net](misuse-without-net.kav) | misuse | negative | A `pub fn` without `uses Net` |
| [recipes-ask-for-a-quote](recipes-ask-for-a-quote.kav) | recipes | positive | A cart posted, a quote with its total back |
| [conformance: http-post-json-takes-a-json-value](../../../conformance/14-standard-library/http-post-json-takes-a-json-value.kav) | misuse | negative | Covered by conformance: a record where `Json` goes |
| [conformance: http-json-calls-fail-on-any-status-but-2xx](../../../conformance/14-standard-library/http-json-calls-fail-on-any-status-but-2xx.kav) | fails | failure | Covered by conformance: `Status(code)` |
| [conformance: http-json-bodies-that-dont-fit-are-bad-json](../../../conformance/14-standard-library/http-json-bodies-that-dont-fit-are-bad-json.kav) | fails | failure | Covered by conformance: `BadJson` |
| [conformance: http-json-calls-say-application-json](../../../conformance/14-standard-library/http-json-calls-say-application-json.kav) | edges | positive | Covered by conformance: the content type |
| n/a | stages | | needing `Net` is checked as for `http.post` ([misuse-without-net](misuse-without-net.kav)); under `Net = fake` the spec doesn't say what JSON the fake server's generated body holds, so the decoded result isn't fixed |
