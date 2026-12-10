# std.http.serve

`http.serve(listener, handler, limits: ServeLimits(), cert: String = "", key: String = "", http3: Bool = false, clients: String = "") ! NetError` serves HTTP on `listener`, answering each request with `handler: fn(Request) -> Response`, each connection in a task of its own, each client held to `limits`. It runs until the function that called it returns, and needs `Net` ([spec 14.11](../../../../docs/spec/14-standard-library/11-http/README.md)).

| Case | Category | Check | About |
|---|---|---|---|
| [basic-serve-a-greeting](basic-serve-a-greeting.kav) | basic | positive | A named handler answers a request |
| [inputs-a-lambda](inputs-a-lambda.kav) | inputs | positive | The handler as a lambda written in place |
| [inputs-a-function-a-call-returns](inputs-a-function-a-call-returns.kav) | inputs | positive | The handler as a function another function returned |
| [edges-handler-panic-gets-500](edges-handler-panic-gets-500.kav) | edges | positive | A panicking handler gets 500 and the server goes on |
| [edges-header-names-sent-in-lower-case](edges-header-names-sent-in-lower-case.kav) | edges | positive | Header names go out in lower case |
| [misuse-handler-of-the-wrong-type](misuse-handler-of-the-wrong-type.kav) | misuse | negative | A handler from text to text |
| [recipes-route-by-method-and-path](recipes-route-by-method-and-path.kav) | recipes | positive | One handler routes a small API by method and path |
| [recipes-a-json-api-and-its-client](recipes-a-json-api-and-its-client.kav) | recipes | positive | A to-do API and its client in one program |
| [recipes-a-rate-limited-handler](recipes-a-rate-limited-handler.kav) | recipes | positive | 429 with `retry-after` past three requests per API key |
| n/a | nest, chain | | `serve` runs until cancelled and gives no value to use in an expression or chain |
| [conformance: http-serves-and-fetches](../../../conformance/14-standard-library/http-serves-and-fetches.kav) | basic | positive | Covered by conformance |
| [conformance: http-serve-limits-refuse-what-is-too-much](../../../conformance/14-standard-library/http-serve-limits-refuse-what-is-too-much.kav) | edges | positive | Covered by conformance: `ServeLimits` |
| [conformance: http-head-sends-headers-only](../../../conformance/14-standard-library/http-head-sends-headers-only.kav) | edges | positive | Covered by conformance: `HEAD` |
| [edges-query-apart-from-path](edges-query-apart-from-path.kav) | edges | positive | `path` without the query, `query` with it (Known-bug) |
| [conformance: http-responses-never-add-a-line](../../../conformance/14-standard-library/http-responses-never-add-a-line.kav) | fails | failure | Covered by conformance: a bad response header gets 500 |
| [conformance: http3-serving-needs-a-cert-and-key](../../../conformance/14-standard-library/http3-serving-needs-a-cert-and-key.kav) | fails | failure | Covered by conformance: `http3: true` without a certificate |
| [conformance: http-serving-needs-net](../../../conformance/14-standard-library/http-serving-needs-net.kav) | misuse | negative | Covered by conformance: `serve` without `Net` |
| [stages-secret-key-passes-check](stages-secret-key-passes-check.kav) | stages | positive | A server key read with env is a secret, and serve's key takes one, so kavach check accepts it with no reveal; it is checked only, as serving needs a real certificate. |
| n/a | stages | | native code (`run --native` and `build`) spreads handlers over every core and the interpreter answers on one, with the same responses (14.11); the key's secret is checked above |
| n/a | layout | | made by the tool from the other cases (format.md); no line break changes what the call means |
| [forms-network-named-arguments.cases.toml](../forms-network-named-arguments.cases.toml), row `serve` | forms | positive, 1 row | every argument by name, the options too |
| [forms-network-named-by-use.cases.toml](../forms-network-named-by-use.cases.toml), row `serve` | forms | positive, 1 row | named alone after `use std.http.{…}` brings it in |
| [types-typed-handler-and-limits](types-typed-handler-and-limits.kav) | types | positive | a `Listener`, a `fn(Request) -> Response` and a `ServeLimits` in; the `Request`'s fields typed |
| [places-in-a-spawned-helper](places-in-a-spawned-helper.kav) | places | positive | called with `try` in a helper that says `uses Net`, which `main` spawns |
| [mix-a-shared-visit-count](mix-a-shared-visit-count.kav) | mix | positive | a lambda handler counts visits in a `Shared` value |
