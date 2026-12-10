# std.grpc.read

`grpc.read<T>(call) -> T ! GrpcError` decodes a call's message into a `T`; when the client sent several, the first. A handler uses it on the `GrpcCall` it gets. It needs no capability ([spec 14.14](../../../../docs/spec/14-standard-library/14-grpc.md)). The cases build a `GrpcCall(method:, message:, messages:)` by hand, so they need no network.

| Case | Category | Check | About |
|---|---|---|---|
| [basic-read-an-order](basic-read-an-order.kav) | basic | positive | A record from a call |
| [forms-named-arguments.cases.toml](../forms-named-arguments.cases.toml) | forms | positive, 1 row | by name, its type written out: row `read` |
| n/a | layout | | made by the tool from the other cases (format.md); no line break changes what the call means |
| [inputs-first-of-several](inputs-first-of-several.kav) | inputs | positive | The first of several messages |
| [types-record-shapes.cases.toml](../types-record-shapes.cases.toml) | types | positive, 1 row | `T` a record of another shape: row `read` |
| [nest-in-a-handler](nest-in-a-handler.kav) | nest | positive | Inside a handler's `if`, with `catch` |
| [chain-read-then-total](chain-read-then-total.kav) | chain | positive | A list read, filtered, counted |
| [places-in-a-lambda.cases.toml](../places-in-a-lambda.cases.toml) | places | positive, 1 row | inside a lambda `map` runs: row `read` |
| [mix-a-handler-with-match.cases.toml](../mix-a-handler-with-match.cases.toml) | mix | positive, 1 row | picked by `if` or `match` in a handler, each reply matched in a `for` loop: row `read` |
| [mix-a-handler-with-optional-fields.cases.toml](../mix-a-handler-with-optional-fields.cases.toml) | mix | positive, 1 row | in a handler for a record with an optional field and a limit from a module constant; each reply matched with a guard and decoded with a `catch` fallback: row `read` |
| [edges-an-empty-message](edges-an-empty-message.kav) | edges | positive | Zero and the default for an empty message |
| [misuse-kept-as-another-type](misuse-kept-as-another-type.kav) | misuse | negative | The record kept as an `Int` |
| [fails-a-broken-message](fails-a-broken-message.kav) | fails | failure | A message cut off: `BadMessage` |
| [recipes-check-an-order](recipes-check-an-order.kav) | recipes | positive | An order handler refuses an order with no quantity |
| [recipes-two-methods-two-types](recipes-two-methods-two-types.kav) | recipes | positive | a different message type for each method |
| [recipes-an-older-client](recipes-an-older-client.kav) | recipes | positive | an older client's order: a default and a none for the new fields |
| n/a | stages | | no capability, and no `require` the compiler can check against a value known while compiling (7.7): it gives the same result at every stage |
