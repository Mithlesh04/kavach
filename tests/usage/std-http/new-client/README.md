# std.http.new_client

`http.new_client(limits: FetchLimits = FetchLimits(), roots: String = "") -> Client` gives a client that keeps what servers tell it between requests: where an `https://` server also speaks HTTP/3. `c.get(url)`, `c.post(url, body)` and `c.request(method, url, …)` send through it, each response held to `limits`. Making one needs no capability; its requests need `Net` ([spec 14.11](../../../../docs/spec/14-standard-library/11-http/01-client.md)).

| Case | Category | Check | About |
|---|---|---|---|
| [basic-client-get](basic-client-get.kav) | basic | positive | A get through a client |
| [inputs-client-methods](inputs-client-methods.kav) | inputs | positive | get, post and request on one client |
| [nest-new-client-in-place](nest-new-client-in-place.kav) | nest | positive | Made and used in one expression |
| [chain-request-then-header](chain-request-then-header.kav) | chain | positive | A header read and upper-cased |
| [misuse-url-as-number](misuse-url-as-number.kav) | misuse | negative | A number where the URL goes |
| [fails-limits-hold](fails-limits-hold.kav) | fails | failure | `TooLarge` past the client's limits |
| [fails-bad-urls.cases.toml](fails-bad-urls.cases.toml) | fails | failure, 2 rows | URLs refused before anything is sent |
| [recipes-check-stock-with-one-client](recipes-check-stock-with-one-client.kav) | recipes | positive | One client passed to the function that asks for each item |
| [recipes-one-client-shared-by-two-tasks](recipes-one-client-shared-by-two-tasks.kav) | recipes | positive | Copies of one client used by two tasks |
| [recipes-skip-feeds-past-a-size](recipes-skip-feeds-past-a-size.kav) | recipes | positive | A client held to 100 bytes skips a larger feed with `TooLarge` |
| not written | edges | | Moving to HTTP/3 after `alt-svc` needs an `https://` server with a certificate; the spec gives none, and what the client remembers can't be seen in the output |
| n/a | stages | | making a client reaches nothing; its requests are checked as `http.get`'s are |
| n/a | layout | | made by the tool from the other cases (format.md); no line break changes what the call means |
| [forms-network-named-arguments.cases.toml](../forms-network-named-arguments.cases.toml), row `new_client` | forms | positive, 1 row | every argument by name, the options too |
| [forms-network-named-by-use.cases.toml](../forms-network-named-by-use.cases.toml), row `new_client` | forms | positive, 1 row | named alone after `use std.http.{…}` brings it in |
| [types-the-response-it-gives.cases.toml](../types-the-response-it-gives.cases.toml), row `new_client` | types | positive, 1 row | the `Response` and what goes in, held in variables with their types written |
| [places-in-a-helper-with-uses-net.cases.toml](../places-in-a-helper-with-uses-net.cases.toml), row `new_client` | places | positive, 1 row | in a `pub fn` that says `uses Net` and passes its error on |
| [places-in-a-spawned-task.cases.toml](../places-in-a-spawned-task.cases.toml), row `new_client` | places | positive, 1 row | in a task of its own, its result from `wait` |
| [places-in-a-lambda.cases.toml](../places-in-a-lambda.cases.toml), row `new_client` | places | positive, 1 row | inside a lambda that `map` runs on each path |
| [mix-network-in-a-for-loop-with-match.cases.toml](../mix-network-in-a-for-loop-with-match.cases.toml), row `new_client` | mix | positive, 1 row | for each path in a `for` loop, with a `match` on the answer |
| [edges.cases.toml](edges.cases.toml) | edges | positive, 3 rows | a body that just fits its limit, a limit of 0 and an empty body, a 204 |
