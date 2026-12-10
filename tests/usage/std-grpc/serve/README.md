# std.grpc.serve

`grpc.serve(listener, handler) ! NetError` serves gRPC on `listener`: each call is answered by `handler: fn(GrpcCall) -> GrpcReply`, each connection in a task of its own. A `GrpcCall` holds the `method`, the first `message` and every one in `messages`. It needs `Net` ([spec 14.14](../../../../docs/spec/14-standard-library/14-grpc.md)). Every case serves on `127.0.0.1:0` and calls only itself.

| Case | Category | Check | About |
|---|---|---|---|
| [basic-serve-a-greeter](basic-serve-a-greeter.kav) | basic | positive | A handler answers a call |
| [forms-network-named-arguments.cases.toml](../forms-network-named-arguments.cases.toml) | forms | positive, 1 row | every argument by name: row `serve` |
| n/a | layout | | made by the tool from the other cases (format.md); no line break changes what the call means |
| [inputs.cases.toml](inputs.cases.toml) | inputs | positive, 3 rows | The handler as a named function, a lambda, a function a call returns |
| n/a | types | | it takes a listener and a handler of one fixed type; it has no type parameter |
| n/a | nest, chain | | `serve` runs until cancelled and gives no value to use |
| [places-in-a-helper](places-in-a-helper.kav) | places | positive | in a helper function a spawned task runs |
| [mix-network-in-a-for-loop.cases.toml](../mix-network-in-a-for-loop.cases.toml) | mix | positive, 1 row | with a `for` loop or a handler that matches the method: row `serve` |
| [mix-network-with-optional-fields.cases.toml](../mix-network-with-optional-fields.cases.toml) | mix | positive, 1 row | in a `for` loop with a `catch` fallback, against a handler that matches a request's optional field with a guard: row `serve` |
| [edges-methods-chosen-by-the-handler](edges-methods-chosen-by-the-handler.kav) | edges | positive | Two methods on one server |
| [misuse-without-net](misuse-without-net.kav) | misuse | negative | A `pub fn` without `uses Net` |
| [misuse-handler-of-the-wrong-type](misuse-handler-of-the-wrong-type.kav) | misuse | negative | An HTTP handler where a gRPC one goes |
| [conformance: grpc-calls-from-types](../../../conformance/14-standard-library/grpc-calls-from-types.kav) | fails | failure | Covered by conformance: a handler's `failed` reaches the client |
| [recipes-a-stock-service](recipes-a-stock-service.kav) | recipes | failure | Two methods, a refused reservation, an unknown method |
| [recipes-a-key-value-store](recipes-a-key-value-store.kav) | recipes | positive | a key-value store in a Shared dict |
| [recipes-a-sign-in-service](recipes-a-sign-in-service.kav) | recipes | positive | passwords checked against Argon2 hashes, UNAUTHENTICATED |
| n/a | stages | | it takes a `Listener`, which only code with `Net` opens; a `test` block without `uses Net` is refused at that line ([std-net](../../std-net/stages-test-needs-net.cases.toml)) |
