# std.grpc.read_all

`grpc.read_all<T>(call) -> [T] ! GrpcError` decodes every message the client sent on a call (`call.messages`), in order, each into a `T`. A handler of a client-streaming call uses it. It needs no capability ([spec 14.14](../../../../docs/spec/14-standard-library/14-grpc.md)). The cases build the `GrpcCall` by hand, so they need no network.

| Case | Category | Check | About |
|---|---|---|---|
| [basic-read-every-message](basic-read-every-message.kav) | basic | positive | Three messages, in order |
| [conformance: grpc-client-streams-send-every-message](../../../conformance/14-standard-library/grpc-client-streams-send-every-message.kav) | basic | positive | Covered by conformance: over the network |
| [forms-named-arguments.cases.toml](../forms-named-arguments.cases.toml) | forms | positive, 1 row | by name, its type written out: row `read_all` |
| n/a | layout | | made by the tool from the other cases (format.md); no line break changes what the call means |
| n/a | inputs | | It takes one `GrpcCall`; where its messages come from is `call_stream`'s inputs |
| [types-record-shapes.cases.toml](../types-record-shapes.cases.toml) | types | positive, 1 row | `T` a record of another shape: row `read_all` |
| [nest-sum-in-a-reply](nest-sum-in-a-reply.kav) | nest | positive | Inside the reply a handler builds |
| [chain-read-all-filter](chain-read-all-filter.kav) | chain | positive | Filtered and counted |
| [places-in-a-lambda.cases.toml](../places-in-a-lambda.cases.toml) | places | positive, 1 row | inside a lambda `map` runs: row `read_all` |
| [mix-a-handler-with-match.cases.toml](../mix-a-handler-with-match.cases.toml) | mix | positive, 1 row | picked by `if` or `match` in a handler, each reply matched in a `for` loop: row `read_all` |
| [mix-a-handler-with-optional-fields.cases.toml](../mix-a-handler-with-optional-fields.cases.toml) | mix | positive, 1 row | in a handler for a record with an optional field and a limit from a module constant; each reply matched with a guard and decoded with a `catch` fallback: row `read_all` |
| [edges.cases.toml](edges.cases.toml) | edges | positive, 4 rows | None, one, an empty message, a hundred |
| [misuse-list-kept-as-one](misuse-list-kept-as-one.kav) | misuse | negative | The list kept as one record |
| [fails-one-broken-message](fails-one-broken-message.kav) | fails | failure | One message cut off |
| [recipes-add-up-a-cart](recipes-add-up-a-cart.kav) | recipes | positive | A cart handler totals every line streamed to it |
| [recipes-a-bulk-insert-with-a-limit](recipes-a-bulk-insert-with-a-limit.kav) | recipes | positive | at most three rows per call |
| [recipes-merge-batches-in-order](recipes-merge-batches-in-order.kav) | recipes | positive | batches joined and sorted |
| n/a | stages | | no capability, and no `require` the compiler can check against a value known while compiling (7.7): it gives the same result at every stage |
