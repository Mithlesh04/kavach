# std.grpc.each_stream

`grpc.each_stream<Req, Res>(target, method, requests, on) ! GrpcError` is two-way streaming: it sends every request, ends its side of the stream, then runs `on` for each message of the answer as it arrives, like `each`. The handler sees all the requests at once; for a back-and-forth, use a conversation (`talk_with`). It needs `Net` ([spec 14.14](../../../../docs/spec/14-standard-library/14-grpc.md)). Every case calls a server the same program starts on `127.0.0.1:0`.

| Case | Category | Check | About |
|---|---|---|---|
| [basic-measure-each-word](basic-measure-each-word.kav) | basic | positive | Two requests, two answers |
| [forms-network-named-arguments.cases.toml](../forms-network-named-arguments.cases.toml) | forms | positive, 1 row | every argument by name: row `each_stream` |
| n/a | layout | | made by the tool from the other cases (format.md); no line break changes what the call means |
| n/a | inputs | | The requests are one list; the ways to pass a value are `call`'s inputs |
| [types-request-and-answer.cases.toml](../types-request-and-answer.cases.toml) | types | positive, 1 row | two record types as `Req` and `Res`: row `each_stream` |
| n/a | nest, chain | | `each_stream` gives no value: its results come through `on` |
| [places-in-a-spawned-task.cases.toml](../places-in-a-spawned-task.cases.toml) | places | positive, 1 row | in a spawned task, out of `wait`: row `each_stream` |
| [mix-network-in-a-for-loop.cases.toml](../mix-network-in-a-for-loop.cases.toml) | mix | positive, 1 row | with a `for` loop or a handler that matches the method: row `each_stream` |
| [mix-network-with-optional-fields.cases.toml](../mix-network-with-optional-fields.cases.toml) | mix | positive, 1 row | in a `for` loop with a `catch` fallback, against a handler that matches a request's optional field with a guard: row `each_stream` |
| [edges-answers-after-all-requests](edges-answers-after-all-requests.kav) | edges | positive | Every request is there before the first answer |
| [misuse-one-request-not-a-list](misuse-one-request-not-a-list.kav) | misuse | negative | One request where a list goes |
| [conformance: grpc-two-way-streams](../../../conformance/14-standard-library/grpc-two-way-streams.kav) | fails | failure | Covered by conformance: no requests, answered with `Status` |
| [recipes-price-a-shopping-list](recipes-price-a-shopping-list.kav) | recipes | positive | Each line of a shopping list priced as it comes back |
| [recipes-a-phrasebook](recipes-a-phrasebook.kav) | recipes | positive | words sent, translations streamed back |
| [recipes-running-totals](recipes-running-totals.kav) | recipes | positive | sales sent, running totals streamed back |
| [stages-test-needs-net.cases.toml](../stages-test-needs-net.cases.toml), row `std.grpc.each_stream` | stages | negative | `main` has every capability; a `test` block without `uses Net` is refused at check |
