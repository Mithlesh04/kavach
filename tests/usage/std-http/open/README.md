# std.http.open

`http.open(url, limits: FetchLimits = FetchLimits(), roots: String = "") -> Session ! HttpError` opens one HTTP/1.1 connection to the server of `url`, an `https://` server's certificate checked with `roots`, and keeps it for several requests: `s.get(path)`, `s.post(path, body)`, `s.request(method, path, …)`, then `s.close()`. The URL's path is not used. It needs `Net` ([spec 14.11](../../../../docs/spec/14-standard-library/11-http/01-client.md)).

| Case | Category | Check | About |
|---|---|---|---|
| [basic-two-requests-one-session](basic-two-requests-one-session.kav) | basic | positive | Two gets on one session |
| [inputs-path-is-not-used](inputs-path-is-not-used.kav) | inputs | positive | The URL's path is ignored |
| [nest-open-in-a-call](nest-open-in-a-call.kav) | nest | positive | The session passed straight to a function |
| [chain-session-post-then-get](chain-session-post-then-get.kav) | chain | positive | Post then get, each answer used at once |
| [misuse-path-as-number](misuse-path-as-number.kav) | misuse | negative | A number where the path goes |
| [fails-bad-urls.cases.toml](fails-bad-urls.cases.toml) | fails | failure, 3 rows | URLs refused before connecting |
| [recipes-page-through-results](recipes-page-through-results.kav) | recipes | positive | Pages fetched on one session until one is empty |
| [recipes-sign-in-then-send-the-cookie](recipes-sign-in-then-send-the-cookie.kav) | recipes | positive | A session signs in and sends the cookie it got |
| [recipes-ship-compressed-log-batches](recipes-ship-compressed-log-batches.kav) | recipes | positive | zstd batches sent over one session |
| [conformance: http-sessions-reuse-one-connection](../../../conformance/14-standard-library/http-sessions-reuse-one-connection.kav) | edges | positive | Covered by conformance: one connection, lengths and chunks |
| [conformance: http-sessions-fail-once-the-server-closes](../../../conformance/14-standard-library/http-sessions-fail-once-the-server-closes.kav) | fails | failure | Covered by conformance: the server closed the connection |
| [conformance: http-every-call-refuses-urls-that-are-not-http](../../../conformance/14-standard-library/http-every-call-refuses-urls-that-are-not-http.kav) | fails | failure | Covered by conformance: `ws://` |
| [stages-test-needs-uses.cases.toml](../stages-test-needs-uses.cases.toml), row `std.http.open` | stages | negative | `main` has every capability; a `test` block without `uses` is refused at check |
| n/a | layout | | made by the tool from the other cases (format.md); no line break changes what the call means |
| [forms-network-named-arguments.cases.toml](../forms-network-named-arguments.cases.toml), row `open` | forms | positive, 1 row | every argument by name, the options too |
| [forms-network-named-by-use.cases.toml](../forms-network-named-by-use.cases.toml), row `open` | forms | positive, 1 row | named alone after `use std.http.{…}` brings it in |
| [types-the-response-it-gives.cases.toml](../types-the-response-it-gives.cases.toml), row `open` | types | positive, 1 row | the `Response` and what goes in, held in variables with their types written |
| [places-in-a-helper-with-uses-net.cases.toml](../places-in-a-helper-with-uses-net.cases.toml), row `open` | places | positive, 1 row | in a `pub fn` that says `uses Net` and passes its error on |
| [places-in-a-spawned-task.cases.toml](../places-in-a-spawned-task.cases.toml), row `open` | places | positive, 1 row | in a task of its own, its result from `wait` |
| [mix-network-in-a-for-loop-with-match.cases.toml](../mix-network-in-a-for-loop-with-match.cases.toml), row `open` | mix | positive, 1 row | for each path in a `for` loop, with a `match` on the answer |
