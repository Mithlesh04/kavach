# std.http.request

`http.request(method, url, headers: [Header] = [], body: Bytes = Bytes([]), limits: FetchLimits = FetchLimits(), roots: String = "") -> Response ! HttpError` sends any method with the headers and body given. It needs `Net`. A method and a header name must be HTTP tokens, and a header value holds no CR, LF or NUL, or the call fails with `BadMessage` before anything is sent ([spec 14.11](../../../../docs/spec/14-standard-library/11-http/README.md)).

| Case | Category | Check | About |
|---|---|---|---|
| [basic-options-request](basic-options-request.kav) | basic | positive | An OPTIONS request |
| [inputs.cases.toml](inputs.cases.toml) | inputs | positive, 4 rows | Methods that are tokens, from a variable |
| [nest-status-in-a-comparison](nest-status-in-a-comparison.kav) | nest | positive | The status of a DELETE compared in place |
| [chain-header-to-count](chain-header-to-count.kav) | chain | positive | A response header split and counted |
| [edges.cases.toml](edges.cases.toml) | edges | positive, 3 rows | Header values past ASCII, with a colon, one letter |
| [misuse-headers-as-text](misuse-headers-as-text.kav) | misuse | negative | Header lines as text |
| [fails-not-a-token.cases.toml](fails-not-a-token.cases.toml) | fails | failure, 6 rows | Methods and header names that aren't tokens |
| [recipes-update-with-a-bearer-token](recipes-update-with-a-bearer-token.kav) | recipes | positive | A PUT let in with its token, refused without it |
| [recipes-a-signed-webhook](recipes-a-signed-webhook.kav) | recipes | positive | An HMAC-signed webhook: a changed body or no signature refused |
| [recipes-a-small-key-value-store](recipes-a-small-key-value-store.kav) | recipes | positive | PUT and GET on a Shared dict, 405 for DELETE |
| [conformance: http-requests-take-any-method-and-headers](../../../conformance/14-standard-library/http-requests-take-any-method-and-headers.kav) | basic | positive | Covered by conformance: PUT, DELETE, PATCH, `host` not twice |
| [conformance: http-methods-and-headers-never-add-a-line-to-a-request](../../../conformance/14-standard-library/http-methods-and-headers-never-add-a-line-to-a-request.kav) | fails | failure | Covered by conformance: CR and LF in methods and headers |
| [conformance: http-responses-past-the-fetch-limits-fail](../../../conformance/14-standard-library/http-responses-past-the-fetch-limits-fail.kav) | fails | failure | Covered by conformance: `limits:` and `TooLarge` |
| [stages-test-needs-uses.cases.toml](../stages-test-needs-uses.cases.toml), row `std.http.request` | stages | negative | `main` has every capability; a `test` block without `uses` is refused at check |
| [stages-fake-network.cases.toml](../stages-fake-network.cases.toml), row `std.http.request` | stages | positive | under `kavach test` with `Net = fake` nothing leaves the machine: a failed connection, or a status of 200, 404 or 500 |
| n/a | layout | | made by the tool from the other cases (format.md); no line break changes what the call means |
| [forms-network-named-arguments.cases.toml](../forms-network-named-arguments.cases.toml), row `request` | forms | positive, 1 row | every argument by name, the options too |
| [forms-network-named-by-use.cases.toml](../forms-network-named-by-use.cases.toml), row `request` | forms | positive, 1 row | named alone after `use std.http.{…}` brings it in |
| [types-the-response-it-gives.cases.toml](../types-the-response-it-gives.cases.toml), row `request` | types | positive, 1 row | the `Response` and what goes in, held in variables with their types written |
| [places-in-a-helper-with-uses-net.cases.toml](../places-in-a-helper-with-uses-net.cases.toml), row `request` | places | positive, 1 row | in a `pub fn` that says `uses Net` and passes its error on |
| [places-in-a-spawned-task.cases.toml](../places-in-a-spawned-task.cases.toml), row `request` | places | positive, 1 row | in a task of its own, its result from `wait` |
| [places-in-a-lambda.cases.toml](../places-in-a-lambda.cases.toml), row `request` | places | positive, 1 row | inside a lambda that `map` runs on each path |
| [mix-network-in-a-for-loop-with-match.cases.toml](../mix-network-in-a-for-loop-with-match.cases.toml), row `request` | mix | positive, 1 row | for each path in a `for` loop, with a `match` on the answer |
