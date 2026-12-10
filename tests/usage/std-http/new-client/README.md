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
| not written | edges | | Moving to HTTP/3 after `alt-svc` needs an `https://` server with a certificate; the spec gives none, and what the client remembers can't be seen in the output |
| n/a | stages | | making a client reaches nothing; its requests are checked as `http.get`'s are |
