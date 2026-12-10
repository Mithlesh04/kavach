# std.grpc.each

`grpc.each<Req, Res>(target, method, request, on) ! GrpcError` is server streaming: it sends `request` and runs `on: fn(Res)` for each message of the answer as it arrives, returning when the server finishes with status OK, or failing with `Status` as `call` does. It needs `Net` ([spec 14.14](../../../../docs/spec/14-standard-library/14-grpc.md)). Every case calls a server the same program starts on `127.0.0.1:0`.

| Case | Category | Check | About |
|---|---|---|---|
| [basic-count-down](basic-count-down.kav) | basic | positive | Three messages, in order, then the end |
| [forms-network-named-arguments.cases.toml](../forms-network-named-arguments.cases.toml) | forms | positive, 1 row | every argument by name: row `each` |
| n/a | layout | | made by the tool from the other cases (format.md); no line break changes what the call means |
| n/a | inputs | | The request is passed as `call`'s is; `on` as a lambda or a named function is shown here and in misuse |
| [types-request-and-answer.cases.toml](../types-request-and-answer.cases.toml) | types | positive, 1 row | two record types as `Req` and `Res`: row `each` |
| n/a | nest, chain | | `each` gives no value: its results come through `on` |
| [places-in-a-spawned-task.cases.toml](../places-in-a-spawned-task.cases.toml) | places | positive, 1 row | in a spawned task, out of `wait`: row `each` |
| [mix-network-in-a-for-loop.cases.toml](../mix-network-in-a-for-loop.cases.toml) | mix | positive, 1 row | with a `for` loop or a handler that matches the method: row `each` |
| [mix-network-with-optional-fields.cases.toml](../mix-network-with-optional-fields.cases.toml) | mix | positive, 1 row | in a `for` loop with a `catch` fallback, against a handler that matches a request's optional field with a guard: row `each` |
| [edges-an-empty-stream](edges-an-empty-stream.kav) | edges | positive | No messages: `on` never runs |
| [misuse-function-of-another-type](misuse-function-of-another-type.kav) | misuse | negative | A function of `String` where `fn(News)` goes |
| [conformance: grpc-streams-deliver-each-message](../../../conformance/14-standard-library/grpc-streams-deliver-each-message.kav) | fails | failure | Covered by conformance: `Status` from the handler |
| [conformance: grpc-a-server-nobody-runs-is-a-network-error](../../../conformance/14-standard-library/grpc-a-server-nobody-runs-is-a-network-error.kav) | fails | failure | Covered by conformance: nobody listening |
| [recipes-track-a-parcel](recipes-track-a-parcel.kav) | recipes | failure | Each step of a parcel shown; an unknown parcel is `NOT_FOUND` |
| [recipes-a-progress-bar](recipes-a-progress-bar.kav) | recipes | positive | a progress bar from streamed updates |
| [recipes-follow-the-log-from-a-level](recipes-follow-the-log-from-a-level.kav) | recipes | positive | log lines at or above a level; an unknown level fails |
| [stages-test-needs-net.cases.toml](../stages-test-needs-net.cases.toml), row `std.grpc.each` | stages | negative | `main` has every capability; a `test` block without `uses Net` is refused at check |
