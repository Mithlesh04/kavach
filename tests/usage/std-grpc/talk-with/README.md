# std.grpc.talk_with

`grpc.talk_with<Req, Res>(target, method, first, on) ! GrpcError` holds a conversation: it sends the messages in `first`, then, as each answer arrives, runs `on: fn(Res) -> [Req]?`, sending the messages it gives, or ending the client's side when it gives `none`. It returns when the server ends the call. It needs `Net` ([spec 14.14](../../../../docs/spec/14-standard-library/14-grpc.md)). Every case talks to a server the same program starts on `127.0.0.1:0`.

| Case | Category | Check | About |
|---|---|---|---|
| [basic-count-to-three](basic-count-to-three.kav) | basic | positive | Turn by turn until `none` |
| [edges-none-at-the-first-answer](edges-none-at-the-first-answer.kav) | edges | positive | One message each way |
| [edges-several-messages-at-once](edges-several-messages-at-once.kav) | edges | positive | Two first messages, an empty turn, then one more |
| [misuse-one-message-not-a-list](misuse-one-message-not-a-list.kav) | misuse | negative | One message where a list goes |
| [recipes-read-every-page](recipes-read-every-page.kav) | recipes | positive | A long list read page by page until the last |
| [conformance: grpc-talks-answer-as-messages-arrive](../../../conformance/14-standard-library/grpc-talks-answer-as-messages-arrive.kav) | fails | failure | Covered by conformance: the server ends with `Status` |
| n/a | inputs | | `first` is one list and `on` one function, shown here; values are passed as `call`'s inputs show |
| n/a | nest, chain | | `talk_with` gives no value: its results come through `on` |
| [stages-test-needs-net.cases.toml](../stages-test-needs-net.cases.toml), row `std.grpc.talk_with` | stages | negative | `main` has every capability; a `test` block without `uses Net` is refused at check |
