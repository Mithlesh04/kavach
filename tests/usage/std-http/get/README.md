# std.http.get

`http.get(url) -> Response ! HttpError` sends `GET url` and gives the `Response`: its `status`, `headers` and `body`. It needs `Net`. The URL must be a plain `http://` or `https://` URL; anything else is `BadUrl` before anything is sent ([spec 14.11](../../../../docs/spec/14-standard-library/11-http/README.md)).

| Case | Category | Check | About |
|---|---|---|---|
| [basic-fetch-a-page](basic-fetch-a-page.kav) | basic | positive | Fetch a page and print its status and body |
| [inputs.cases.toml](inputs.cases.toml) | inputs | positive, 4 rows | The URL as text joined in place, a template, a list item, a deep path |
| [nest-status-in-a-condition](nest-status-in-a-condition.kav) | nest | positive | The status read inside an `if` |
| [chain-body-to-words](chain-body-to-words.kav) | chain | positive | Body to text to words to a count |
| [edges.cases.toml](edges.cases.toml) | edges | positive, 4 rows | A fragment is not sent, `..` is sent as written, the root path, the `?query` left out of `r.path` |
| [edges-no-content-has-no-body](edges-no-content-has-no-body.kav) | edges | positive | A 204 answer has no body |
| [misuse-port-number-for-url](misuse-port-number-for-url.kav) | misuse | negative | A number where the URL goes |
| [fails-bad-urls.cases.toml](fails-bad-urls.cases.toml) | fails | failure, 6 rows | Ports, hosts, users and schemes the client refuses: written in the code, still an error while running, not a compile error |
| [recipes-find-broken-links](recipes-find-broken-links.kav) | recipes | positive | A link checker lists the pages that don't answer 200 |
| [recipes-follow-robots-rules](recipes-follow-robots-rules.kav) | recipes | positive | robots.txt read first, blocked paths skipped |
| [recipes-uptime-of-three-endpoints](recipes-uptime-of-three-endpoints.kav) | recipes | positive | Statuses sorted into up, down and misconfigured by range patterns |
| [conformance: http-serves-and-fetches](../../../conformance/14-standard-library/http-serves-and-fetches.kav) | basic | positive | Covered by conformance: get, post, 404 and `ftp://` |
| [conformance: http-a-refused-connection-is-a-network-error](../../../conformance/14-standard-library/http-a-refused-connection-is-a-network-error.kav) | fails | failure | Covered by conformance: nobody listening |
| [conformance: http-urls-never-add-a-line-to-a-request](../../../conformance/14-standard-library/http-urls-never-add-a-line-to-a-request.kav) | fails | failure | Covered by conformance: control characters, user and password |
| [conformance: http-calls-need-net](../../../conformance/14-standard-library/http-calls-need-net.kav) | misuse | negative | Covered by conformance: `get` without `Net` |
| [stages-test-needs-uses.cases.toml](../stages-test-needs-uses.cases.toml), row `std.http.get` | stages | negative | `main` has every capability; a `test` block without `uses` is refused at check |
| [stages-fake-network.cases.toml](../stages-fake-network.cases.toml), row `std.http.get` | stages | positive | under `kavach test` with `Net = fake` nothing leaves the machine: a failed connection, or a status of 200, 404 or 500 |
| n/a | layout | | made by the tool from the other cases (format.md); no line break changes what the call means |
| [forms-network-named-arguments.cases.toml](../forms-network-named-arguments.cases.toml), row `get` | forms | positive, 1 row | every argument by name, the options too |
| [forms-network-named-by-use.cases.toml](../forms-network-named-by-use.cases.toml), row `get` | forms | positive, 1 row | named alone after `use std.http.{…}` brings it in |
| [types-the-response-it-gives.cases.toml](../types-the-response-it-gives.cases.toml), row `get` | types | positive, 1 row | the `Response` and what goes in, held in variables with their types written |
| [places-in-a-helper-with-uses-net.cases.toml](../places-in-a-helper-with-uses-net.cases.toml), row `get` | places | positive, 1 row | in a `pub fn` that says `uses Net` and passes its error on |
| [places-in-a-spawned-task.cases.toml](../places-in-a-spawned-task.cases.toml), row `get` | places | positive, 1 row | in a task of its own, its result from `wait` |
| [places-in-a-lambda.cases.toml](../places-in-a-lambda.cases.toml), row `get` | places | positive, 1 row | inside a lambda that `map` runs on each path |
| [mix-network-in-a-for-loop-with-match.cases.toml](../mix-network-in-a-for-loop-with-match.cases.toml), row `get` | mix | positive, 1 row | for each path in a `for` loop, with a `match` on the answer |
