# std.grpc.failed

`grpc.failed(code, message) -> GrpcReply` makes a handler's answer with a gRPC status other than OK: `GrpcReply.Failed(code, message)` (`3` is `INVALID_ARGUMENT`, `5` `NOT_FOUND`, …). The client's call then fails with `Status(code, message)`, the message as it was. It needs no capability ([spec 14.14](../../../../docs/spec/14-standard-library/14-grpc.md)).

| Case | Category | Check | About |
|---|---|---|---|
| [basic-not-found](basic-not-found.kav) | basic | positive | A `NOT_FOUND` answer, printed |
| [forms-named-arguments.cases.toml](../forms-named-arguments.cases.toml) | forms | positive, 1 row | by name, its type written out: row `failed` |
| n/a | layout | | made by the tool from the other cases (format.md); no line break changes what the call means |
| [inputs.cases.toml](inputs.cases.toml) | inputs | positive, 3 rows | Literals, variables, computed |
| n/a | types | | it takes an `Int` and a `String` and gives a `GrpcReply`; it has no type parameter |
| [nest-as-an-early-return](nest-as-an-early-return.kav) | nest | positive | Returned early from a handler |
| n/a | chain | | A `GrpcReply` has no methods: it is returned or matched |
| [places-in-a-lambda.cases.toml](../places-in-a-lambda.cases.toml) | places | positive, 1 row | inside a lambda `map` runs: row `failed` |
| [mix-a-handler-with-match.cases.toml](../mix-a-handler-with-match.cases.toml) | mix | positive, 1 row | picked by `if` or `match` in a handler, each reply matched in a `for` loop: row `failed` |
| [mix-a-handler-with-optional-fields.cases.toml](../mix-a-handler-with-optional-fields.cases.toml) | mix | positive, 1 row | in a handler for a record with an optional field and a limit from a module constant; each reply matched with a guard and decoded with a `catch` fallback: row `failed` |
| [edges.cases.toml](edges.cases.toml) | edges | positive, 4 rows | Empty, past ASCII, `%`, code 16 |
| [conformance: grpc-status-messages-are-percent-encoded](../../../conformance/14-standard-library/grpc-status-messages-are-percent-encoded.kav) | edges | positive | Covered by conformance: CR, LF and `%` on the wire |
| [misuse-code-as-text](misuse-code-as-text.kav) | misuse | negative | A status name where the number goes |
| [conformance: grpc-failed-keeps-its-code-and-message](../../../conformance/14-standard-library/grpc-failed-keeps-its-code-and-message.kav) | fails | failure | Covered by conformance: the client's call fails with `Status` |
| [recipes-errors-to-statuses](recipes-errors-to-statuses.kav) | recipes | positive | A handler's own errors turned into gRPC statuses |
| [recipes-check-a-sign-up](recipes-check-a-sign-up.kav) | recipes | positive | the first problem of a sign-up as INVALID_ARGUMENT |
| [recipes-a-rate-limited-handler](recipes-a-rate-limited-handler.kav) | recipes | positive | RESOURCE_EXHAUSTED after two calls, counted in a Shared dict |
| n/a | stages | | no capability, and no `require` the compiler can check against a value known while compiling (7.7): it gives the same result at every stage |
