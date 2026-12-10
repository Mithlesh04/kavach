# std.grpc.talk_with

`grpc.talk_with<Req, Res>(target, method, first, on) ! GrpcError` holds a conversation: it sends the messages in `first`, then, as each answer arrives, runs `on: fn(Res) -> [Req]?`, sending the messages it gives, or ending the client's side when it gives `none`. It returns when the server ends the call. It needs `Net` ([spec 14.14](../../../../docs/spec/14-standard-library/14-grpc.md)). Every case talks to a server the same program starts on `127.0.0.1:0`.

| Case | Category | Check | About |
|---|---|---|---|
| [basic-count-to-three](basic-count-to-three.kav) | basic | positive | Turn by turn until `none` |
| [forms-network-named-arguments.cases.toml](../forms-network-named-arguments.cases.toml) | forms | positive, 1 row | every argument by name: row `talk_with` |
| n/a | layout | | made by the tool from the other cases (format.md); no line break changes what the call means |
| n/a | inputs | | `first` is one list and `on` one function, shown here; values are passed as `call`'s inputs show |
| [types-request-and-answer.cases.toml](../types-request-and-answer.cases.toml) | types | positive, 1 row | two record types as `Req` and `Res`: row `talk_with` |
| n/a | nest, chain | | `talk_with` gives no value: its results come through `on` |
| [places-in-a-spawned-task.cases.toml](../places-in-a-spawned-task.cases.toml) | places | positive, 1 row | in a spawned task, out of `wait`: row `talk_with` |
| [mix-network-in-a-for-loop.cases.toml](../mix-network-in-a-for-loop.cases.toml) | mix | positive, 1 row | with a `for` loop or a handler that matches the method: row `talk_with` |
| [mix-network-with-optional-fields.cases.toml](../mix-network-with-optional-fields.cases.toml) | mix | positive, 1 row | in a `for` loop with a `catch` fallback, against a handler that matches a request's optional field with a guard: row `talk_with` |
| [edges-none-at-the-first-answer](edges-none-at-the-first-answer.kav) | edges | positive | One message each way |
| [edges-several-messages-at-once](edges-several-messages-at-once.kav) | edges | positive | Two first messages, an empty turn, then one more |
| [misuse-one-message-not-a-list](misuse-one-message-not-a-list.kav) | misuse | negative | One message where a list goes |
| [conformance: grpc-talks-answer-as-messages-arrive](../../../conformance/14-standard-library/grpc-talks-answer-as-messages-arrive.kav) | fails | failure | Covered by conformance: the server ends with `Status` |
| [recipes-read-every-page](recipes-read-every-page.kav) | recipes | positive | A long list read page by page until the last |
| [recipes-fill-a-cart-turn-by-turn](recipes-fill-a-cart-turn-by-turn.kav) | recipes | positive | the next item sent after each running total |
| [recipes-a-quiz](recipes-a-quiz.kav) | recipes | positive | questions answered from a dict until the quiz is over |
| [stages-test-needs-net.cases.toml](../stages-test-needs-net.cases.toml), row `std.grpc.talk_with` | stages | negative | `main` has every capability; a `test` block without `uses Net` is refused at check |
