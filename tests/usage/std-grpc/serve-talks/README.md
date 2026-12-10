# std.grpc.serve_talks

`grpc.serve_talks(listener, handler, talks) ! NetError` serves like `grpc.serve`, but holds a conversation on each method in `talks: [String]`: `handler` answers each of its messages as soon as it arrives, `reply` sending one message, `reply_stream` several, and `failed` ending the call. When the client ends its side, the server ends the call with OK. It needs `Net` ([spec 14.14](../../../../docs/spec/14-standard-library/14-grpc.md)). Every case serves on `127.0.0.1:0` and calls only itself.

| Case | Category | Check | About |
|---|---|---|---|
| [basic-echo-each-message](basic-echo-each-message.kav) | basic | positive | Two messages, each answered as it comes |
| [forms-network-named-arguments.cases.toml](../forms-network-named-arguments.cases.toml) | forms | positive, 1 row | every argument by name: row `serve_talks` |
| n/a | layout | | made by the tool from the other cases (format.md); no line break changes what the call means |
| n/a | inputs | | The handler is passed as `serve`'s is ([serve inputs](../serve/inputs.cases.toml)) |
| n/a | types | | it takes a listener and a handler of one fixed type; it has no type parameter |
| n/a | nest, chain | | `serve_talks` runs until cancelled and gives no value to use |
| [places-in-a-helper](places-in-a-helper.kav) | places | positive | in a helper function a spawned task runs |
| [mix-network-in-a-for-loop.cases.toml](../mix-network-in-a-for-loop.cases.toml) | mix | positive, 1 row | with a `for` loop or a handler that matches the method: row `serve_talks` |
| [mix-network-with-optional-fields.cases.toml](../mix-network-with-optional-fields.cases.toml) | mix | positive, 1 row | in a `for` loop with a `catch` fallback, against a handler that matches a request's optional field with a guard: row `serve_talks` |
| [edges-a-method-not-in-talks](edges-a-method-not-in-talks.kav) | edges | positive | Other methods are served as `serve` serves them |
| [misuse-talks-as-one-text](misuse-talks-as-one-text.kav) | misuse | negative | One name where a list goes |
| [conformance: grpc-talks-answer-as-messages-arrive](../../../conformance/14-standard-library/grpc-talks-answer-as-messages-arrive.kav) | fails | failure | Covered by conformance: `failed` ends a conversation with `Status` |
| [recipes-a-guessing-game](recipes-a-guessing-game.kav) | recipes | positive | Each guess answered with a hint as it arrives |
| [recipes-a-help-desk-bot](recipes-a-help-desk-bot.kav) | recipes | positive | a bot that answers each line as it arrives |
| [recipes-a-counter-with-a-limit](recipes-a-counter-with-a-limit.kav) | recipes | positive | a conversation ended with OUT_OF_RANGE |
| n/a | stages | | it takes a `Listener`, which only code with `Net` opens; a `test` block without `uses Net` is refused at that line ([std-net](../../std-net/stages-test-needs-net.cases.toml)) |
