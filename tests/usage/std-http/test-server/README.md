# std.http.test_server

`http.test_server(handler, run: fn(TestServer) ! Error) ! Error` serves `handler` on a free port of `127.0.0.1` while `run` runs, for tests that need a real connection. `s.url` is its address, with no `/` at the end, and `s.stop()` stops it early. The server stops when `run` returns, and `test_server` gives what `run` gave. It needs `Net` ([spec 14.11.9](../../../../docs/spec/14-standard-library/11-http/09-testing.md)).

| Case | Category | Check | About |
|---|---|---|---|
| [basic-get-a-page](basic-get-a-page.kav) | basic | positive | A page fetched from a handler |
| [forms-helpers-network-named-arguments.cases.toml](../forms-helpers-network-named-arguments.cases.toml), row `test_server` | forms | positive, 1 row | every argument by name; `post_form` and `post_multipart` are `Known-bug`: the code names `url` `target` |
| [forms-helpers-network-named-by-use.cases.toml](../forms-helpers-network-named-by-use.cases.toml), row `test_server` | forms | positive, 1 row | named alone after `use std.http.{…}` brings it in |
| [inputs.cases.toml](inputs.cases.toml) | inputs | positive, 4 rows | The handler as a function, a lambda, a call's result; the block as a function |
| [types-helpers-network.cases.toml](../types-helpers-network.cases.toml), row `test_server` | types | positive, 1 row | what goes in and what comes out, held in variables with their types written |
| [nest-helpers-network.cases.toml](../nest-helpers-network.cases.toml), row `test_server` | nest | positive, 1 row | inside another call or expression |
| [chain-helpers-network.cases.toml](../chain-helpers-network.cases.toml), row `test_server` | chain | positive, 1 row | its result feeds the next call |
| [places-helpers-network-in-a-test-block.cases.toml](../places-helpers-network-in-a-test-block.cases.toml), row `test_server` | places | positive, 1 row | in a `test` block with `uses Net`, against a server of the same test |
| [places-helpers-in-a-spawned-task.cases.toml](../places-helpers-in-a-spawned-task.cases.toml), row `test_server` | places | positive, 1 row | in a task of its own, its result from `wait` |
| [mix-helpers-network.cases.toml](../mix-helpers-network.cases.toml), row `clients-in-tasks` | mix | positive, 1 row | with loops, `match`, tasks and `Shared`, as each row says |
| [edges-it-stops-with-its-block](edges-it-stops-with-its-block.kav) | edges | positive | An address kept past the block: nothing answers |
| [edges-one-inside-another](edges-one-inside-another.kav) | edges | positive | Two servers at once, one calling the other |
| [misuse-helpers.cases.toml](../misuse-helpers.cases.toml), row `test_server` | misuse | negative, 1 row | refused when compiling |
| [fails-an-error-in-its-block](fails-an-error-in-its-block.kav) | fails | failure | The block's error comes out of the call |
| [recipes-a-client-tested-against-a-slow-start](recipes-a-client-tested-against-a-slow-start.kav) | recipes | positive | A handler that answers 503 twice, then 200 |
| n/a | stages | | left open: whether a test must say `uses Net`: 11.8 asks for it, and the spec's own example (14.11.9) leaves it out |
| n/a | layout | | made by the tool from the other cases (format.md); no line break changes what the call means |
