# std.grpc.serve_talks

`grpc.serve_talks(listener, handler, talks) ! NetError` serves like `grpc.serve`, but holds a conversation on each method in `talks: [String]`: `handler` answers each of its messages as soon as it arrives, `reply` sending one message, `reply_stream` several, and `failed` ending the call. When the client ends its side, the server ends the call with OK. It needs `Net` ([spec 14.14](../../../../docs/spec/14-standard-library/14-grpc.md)). Every case serves on `127.0.0.1:0` and calls only itself.

| Case | Category | Check | About |
|---|---|---|---|
| [basic-echo-each-message](basic-echo-each-message.kav) | basic | positive | Two messages, each answered as it comes |
| [edges-a-method-not-in-talks](edges-a-method-not-in-talks.kav) | edges | positive | Other methods are served as `serve` serves them |
| [misuse-talks-as-one-text](misuse-talks-as-one-text.kav) | misuse | negative | One name where a list goes |
| [recipes-a-guessing-game](recipes-a-guessing-game.kav) | recipes | positive | Each guess answered with a hint as it arrives |
| [conformance: grpc-talks-answer-as-messages-arrive](../../../conformance/14-standard-library/grpc-talks-answer-as-messages-arrive.kav) | fails | failure | Covered by conformance: `failed` ends a conversation with `Status` |
| n/a | inputs | | The handler is passed as `serve`'s is ([serve inputs](../serve/inputs.cases.toml)) |
| n/a | nest, chain | | `serve_talks` runs until cancelled and gives no value to use |
| n/a | stages | | it takes a `Listener`, which only code with `Net` opens; a `test` block without `uses Net` is refused at that line ([std-net](../../std-net/stages-test-needs-net.cases.toml)) |
