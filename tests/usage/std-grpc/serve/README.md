# std.grpc.serve

`grpc.serve(listener, handler) ! NetError` serves gRPC on `listener`: each call is answered by `handler: fn(GrpcCall) -> GrpcReply`, each connection in a task of its own. A `GrpcCall` holds the `method`, the first `message` and every one in `messages`. It needs `Net` ([spec 14.14](../../../../docs/spec/14-standard-library/14-grpc.md)). Every case serves on `127.0.0.1:0` and calls only itself.

| Case | Category | Check | About |
|---|---|---|---|
| [basic-serve-a-greeter](basic-serve-a-greeter.kav) | basic | positive | A handler answers a call |
| [inputs.cases.toml](inputs.cases.toml) | inputs | positive, 3 rows | The handler as a named function, a lambda, a function a call returns |
| [edges-methods-chosen-by-the-handler](edges-methods-chosen-by-the-handler.kav) | edges | positive | Two methods on one server |
| [misuse-without-net](misuse-without-net.kav) | misuse | negative | A `pub fn` without `uses Net` |
| [misuse-handler-of-the-wrong-type](misuse-handler-of-the-wrong-type.kav) | misuse | negative | An HTTP handler where a gRPC one goes |
| [recipes-a-stock-service](recipes-a-stock-service.kav) | recipes | failure | Two methods, a refused reservation, an unknown method |
| [conformance: grpc-calls-from-types](../../../conformance/14-standard-library/grpc-calls-from-types.kav) | fails | failure | Covered by conformance: a handler's `failed` reaches the client |
| n/a | nest, chain | | `serve` runs until cancelled and gives no value to use |
| n/a | stages | | it takes a `Listener`, which only code with `Net` opens; a `test` block without `uses Net` is refused at that line ([std-net](../../std-net/stages-test-needs-net.cases.toml)) |
