# std.http.h2.request

`h2.request(conn, headers, body) -> H2Message ! H2Error` sends one request over HTTP/2 on the connection `conn` (`headers` start with `:method`, `:scheme`, `:authority`, `:path`) and reads the response, an `H2Message(stream:, headers:, body:)` with `:status` among its headers. Without TLS it speaks to a server that takes HTTP/2 "with prior knowledge", as `http.serve` does. It needs `Net` ([spec 14.11](../../../../docs/spec/14-standard-library/11-http/04-http2.md)).

| Case | Category | Check | About |
|---|---|---|---|
| [basic-get-over-http2](basic-get-over-http2.kav) | basic | positive | A GET to the program's own server |
| [misuse-without-a-body](misuse-without-a-body.kav) | misuse | negative | The body left out |
| [recipes-post-an-order-over-http2](recipes-post-an-order-over-http2.kav) | recipes | positive | One service posts a JSON order to another |
| [recipes-a-json-price-list-over-http2](recipes-a-json-price-list-over-http2.kav) | recipes | positive | A JSON price list read over HTTP/2 and totalled |
| [recipes-send-a-gzip-body-over-http2](recipes-send-a-gzip-body-over-http2.kav) | recipes | positive | A gzip body over HTTP/2, decoded by its content-encoding |
| [conformance: http2-serves-and-fetches](../../../conformance/14-standard-library/http2-serves-and-fetches.kav) | edges | positive | Covered by conformance: a body of 100,000 bytes with flow control |
| [conformance: http2-malformed-request-headers-get-400](../../../conformance/14-standard-library/http2-malformed-request-headers-get-400.kav) | fails | failure | Covered by conformance: a malformed header gets 400 |
| [conformance: http2-answers-past-the-fetch-limits-stop](../../../conformance/14-standard-library/http2-answers-past-the-fetch-limits-stop.kav) | fails | failure | Covered by conformance: an answer past the limits |
| [conformance: http2-connections-take-many-requests](../../../conformance/14-standard-library/http2-connections-take-many-requests.kav) | mix | positive | Covered by conformance: `h2.connect`, many requests on one connection |
| n/a | stages | | it works on a connection or request already open, which only code with `Net` has; the stage rules are those of the call that opened it |
| n/a | layout | | made by the tool from the other cases (format.md); no line break changes what the call means |
| [forms-network-named-arguments.cases.toml](../forms-network-named-arguments.cases.toml), row `h2.request` | forms | positive, 1 row | every argument by name, the options too |
| [forms-network-named-by-use.cases.toml](../forms-network-named-by-use.cases.toml), row `h2.request` | forms | positive, 1 row | named alone after `use std.http.{…}` brings it in |
| [places-in-a-helper-with-uses-net.cases.toml](../places-in-a-helper-with-uses-net.cases.toml), row `h2.request` | places | positive, 1 row | in a `pub fn` that says `uses Net` and passes its error on |
| [places-in-a-spawned-task.cases.toml](../places-in-a-spawned-task.cases.toml), row `h2.request` | places | positive, 1 row | in a task of its own, its result from `wait` |
| [inputs.cases.toml](inputs.cases.toml) | inputs | positive, 4 rows | headers from a variable and from a dict in a loop, a path from a template, a body from a call |
| [types-the-message-it-gives](types-the-message-it-gives.kav) | types | positive | a `Connection`, `[Header]` and `Bytes` in, an `H2Message` out |
| [nest-status-in-a-condition](nest-status-in-a-condition.kav) | nest | positive | the status read inside an `if` |
| [chain-body-to-a-sum](chain-body-to-a-sum.kav) | chain | positive | the body to text, split, summed |
