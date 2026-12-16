# std.http.call

`http.call(handler, method, target, headers: [Header] = [], body: Bytes = Bytes([])) -> Response` runs a handler on a request made as `http.serve` makes one, with no socket, and gives its response as a client reads it: names in lower case, a streamed body read whole, no body for `HEAD`, and 500 for a handler that panics. It needs no capability of its own ([spec 14.11.9](../../../../docs/spec/14-standard-library/11-http/09-testing.md)).

| Case | Category | Check | About |
|---|---|---|---|
| [basic-ask-a-handler](basic-ask-a-handler.kav) | basic | positive | A handler asked by method and target |
| [forms-more-named-arguments.cases.toml](../forms-more-named-arguments.cases.toml), row `call` | forms | positive, 1 row | every argument by name |
| [forms-more-named-by-use.cases.toml](../forms-more-named-by-use.cases.toml), row `call` | forms | positive, 1 row | named alone after `use std.http.{…}` brings it in |
| [inputs.cases.toml](inputs.cases.toml) | inputs | positive, 6 rows | Targets with and without a query, a header in capitals, a body, a handler as a lambda |
| [types-more.cases.toml](../types-more.cases.toml), row `call` | types | positive, 1 row | what goes in and what comes out, held in variables with their types written |
| [nest-more.cases.toml](../nest-more.cases.toml), row `call` | nest | positive, 1 row | inside another call or expression |
| [chain-more.cases.toml](../chain-more.cases.toml), row `call` | chain | positive, 1 row | its result feeds the next call |
| [places-more-in-a-test-block.cases.toml](../places-more-in-a-test-block.cases.toml), row `call` | places | positive, 1 row | in a `test` block, checked with `assert` |
| [places-more-in-a-lambda.cases.toml](../places-more-in-a-lambda.cases.toml), row `call` | places | positive, 1 row | inside a lambda that `map` runs on each item |
| [mix-more.cases.toml](../mix-more.cases.toml), row `two-handlers-in-a-dict` | mix | positive, 1 row | with loops, `match`, records, tasks and dicts, as each row says |
| [edges.cases.toml](edges.cases.toml) | edges | positive, 8 rows | `HEAD`, a panic, a streamed body, header names in lower case, a WebSocket and events not taken over |
| [misuse-more.cases.toml](../misuse-more.cases.toml), row `call` | misuse | negative, 1 row | refused when compiling |
| [recipes-every-route-in-one-table](recipes-every-route-in-one-table.kav) | recipes | positive | Routes checked against the status each must get |
| n/a | fails | | it can't fail: a handler that panics is a 500 |
| n/a | stages | | no capability, and no `require` the compiler can check against a value known while compiling (7.7): it gives the same result at every stage |
| n/a | layout | | made by the tool from the other cases (format.md); no line break changes what the call means |
| [conformance: http-call-runs-a-handler-without-a-socket](../../../conformance/14-standard-library/http-call-runs-a-handler-without-a-socket.kav) | edges | conformance | a header that can't be sent gives 500 |
