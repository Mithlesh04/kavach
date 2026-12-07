# std.grpc.each_stream

`grpc.each_stream<Req, Res>(target, method, requests, on) ! GrpcError` is two-way streaming: it sends every request, ends its side of the stream, then runs `on` for each message of the answer as it arrives, like `each`. The handler sees all the requests at once; for a back-and-forth, use a conversation (`talk_with`). It needs `Net` ([spec 14.14](../../../../docs/spec/14-standard-library/14-grpc.md)). Every case calls a server the same program starts on `127.0.0.1:0`.

| Case | Category | Check | About |
|---|---|---|---|
| [basic-measure-each-word](basic-measure-each-word.kav) | basic | positive | Two requests, two answers |
| [edges-answers-after-all-requests](edges-answers-after-all-requests.kav) | edges | positive | Every request is there before the first answer |
| [misuse-one-request-not-a-list](misuse-one-request-not-a-list.kav) | misuse | negative | One request where a list goes |
| [recipes-price-a-shopping-list](recipes-price-a-shopping-list.kav) | recipes | positive | Each line of a shopping list priced as it comes back |
| [conformance: grpc-two-way-streams](../../../conformance/14-standard-library/grpc-two-way-streams.kav) | fails | failure | Covered by conformance: no requests, answered with `Status` |
| n/a | inputs | | The requests are one list; the ways to pass a value are `call`'s inputs |
| n/a | nest, chain | | `each_stream` gives no value: its results come through `on` |
| [stages-test-needs-net.cases.toml](../stages-test-needs-net.cases.toml), row `std.grpc.each_stream` | stages | negative | `main` has every capability; a `test` block without `uses Net` is refused at check |
