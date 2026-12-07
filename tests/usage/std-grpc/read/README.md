# std.grpc.read

`grpc.read<T>(call) -> T ! GrpcError` decodes a call's message into a `T`; when the client sent several, the first. A handler uses it on the `GrpcCall` it gets. It needs no capability ([spec 14.14](../../../../docs/spec/14-standard-library/14-grpc.md)). The cases build a `GrpcCall(method:, message:, messages:)` by hand, so they need no network.

| Case | Category | Check | About |
|---|---|---|---|
| [basic-read-an-order](basic-read-an-order.kav) | basic | positive | A record from a call |
| [inputs-first-of-several](inputs-first-of-several.kav) | inputs | positive | The first of several messages |
| [nest-in-a-handler](nest-in-a-handler.kav) | nest | positive | Inside a handler's `if`, with `catch` |
| [chain-read-then-total](chain-read-then-total.kav) | chain | positive | A list read, filtered, counted |
| [edges-an-empty-message](edges-an-empty-message.kav) | edges | positive | Zero and the default for an empty message |
| [misuse-kept-as-another-type](misuse-kept-as-another-type.kav) | misuse | negative | The record kept as an `Int` |
| [fails-a-broken-message](fails-a-broken-message.kav) | fails | failure | A message cut off: `BadMessage` |
| [recipes-check-an-order](recipes-check-an-order.kav) | recipes | positive | An order handler refuses an order with no quantity |
| n/a | stages | | no capability, and no `require` the compiler can check against a value known while compiling (7.7): it gives the same result at every stage |
