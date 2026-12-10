# std.http.post

`http.post(url, body) -> Response ! HttpError` sends `POST url` with `body` (`Bytes`) and gives the `Response`. It needs `Net`. A body up to `buffered_body` (1 MB) reaches a handler whole in `r.body` ([spec 14.11](../../../../docs/spec/14-standard-library/11-http/README.md)).

| Case | Category | Check | About |
|---|---|---|---|
| [basic-send-a-note](basic-send-a-note.kav) | basic | positive | Post text and read the handler's answer |
| [inputs.cases.toml](inputs.cases.toml) | inputs | positive, 4 rows | The body from text, a list of bytes, a call's result, joined bytes |
| [nest-status-in-a-message](nest-status-in-a-message.kav) | nest | positive | The status inside a template |
| [chain-answer-to-upper](chain-answer-to-upper.kav) | chain | positive | Body to text, trimmed, upper case |
| [edges.cases.toml](edges.cases.toml) | edges | positive, 4 rows | Empty, past ASCII, every byte, exactly 1 MB |
| [misuse-text-for-bytes](misuse-text-for-bytes.kav) | misuse | negative | Text where `Bytes` go |
| [fails-bad-urls.cases.toml](fails-bad-urls.cases.toml) | fails | failure, 3 rows | URLs refused before anything is sent |
| [recipes-send-a-batch-of-log-lines](recipes-send-a-batch-of-log-lines.kav) | recipes | positive | Log lines posted in one batch |
| [recipes-import-a-days-sales](recipes-import-a-days-sales.kav) | recipes | positive | A CSV of sales summed, 400 for a bad row |
| [recipes-a-compressed-base64-payload](recipes-a-compressed-base64-payload.kav) | recipes | positive | JSON compressed with zstd and sent as base64 text |
| [conformance: http-every-call-refuses-urls-that-are-not-http](../../../conformance/14-standard-library/http-every-call-refuses-urls-that-are-not-http.kav) | fails | failure | Covered by conformance: `ftp://` |
| [stages-test-needs-uses.cases.toml](../stages-test-needs-uses.cases.toml), row `std.http.post` | stages | negative | `main` has every capability; a `test` block without `uses` is refused at check |
| [stages-fake-network.cases.toml](../stages-fake-network.cases.toml), row `std.http.post` | stages | positive | under `kavach test` with `Net = fake` nothing leaves the machine: a failed connection, or a status of 200, 404 or 500 |
| n/a | layout | | made by the tool from the other cases (format.md); no line break changes what the call means |
| [forms-network-named-arguments.cases.toml](../forms-network-named-arguments.cases.toml), row `post` | forms | positive, 1 row | every argument by name, the options too |
| [forms-network-named-by-use.cases.toml](../forms-network-named-by-use.cases.toml), row `post` | forms | positive, 1 row | named alone after `use std.http.{…}` brings it in |
| [types-the-response-it-gives.cases.toml](../types-the-response-it-gives.cases.toml), row `post` | types | positive, 1 row | the `Response` and what goes in, held in variables with their types written |
| [places-in-a-helper-with-uses-net.cases.toml](../places-in-a-helper-with-uses-net.cases.toml), row `post` | places | positive, 1 row | in a `pub fn` that says `uses Net` and passes its error on |
| [places-in-a-spawned-task.cases.toml](../places-in-a-spawned-task.cases.toml), row `post` | places | positive, 1 row | in a task of its own, its result from `wait` |
| [places-in-a-lambda.cases.toml](../places-in-a-lambda.cases.toml), row `post` | places | positive, 1 row | inside a lambda that `map` runs on each path |
| [mix-network-in-a-for-loop-with-match.cases.toml](../mix-network-in-a-for-loop-with-match.cases.toml), row `post` | mix | positive, 1 row | for each path in a `for` loop, with a `match` on the answer |
