# std.grpc.failed

`grpc.failed(code, message) -> GrpcReply` makes a handler's answer with a gRPC status other than OK: `GrpcReply.Failed(code, message)` (`3` is `INVALID_ARGUMENT`, `5` `NOT_FOUND`, …). The client's call then fails with `Status(code, message)`, the message as it was. It needs no capability ([spec 14.14](../../../../docs/spec/14-standard-library/14-grpc.md)).

| Case | Category | Check | About |
|---|---|---|---|
| [basic-not-found](basic-not-found.kav) | basic | positive | A `NOT_FOUND` answer, printed |
| [inputs.cases.toml](inputs.cases.toml) | inputs | positive, 3 rows | Literals, variables, computed |
| [nest-as-an-early-return](nest-as-an-early-return.kav) | nest | positive | Returned early from a handler |
| [edges.cases.toml](edges.cases.toml) | edges | positive, 4 rows | Empty, past ASCII, `%`, code 16 |
| [misuse-code-as-text](misuse-code-as-text.kav) | misuse | negative | A status name where the number goes |
| [recipes-errors-to-statuses](recipes-errors-to-statuses.kav) | recipes | positive | A handler's own errors turned into gRPC statuses |
| [conformance: grpc-failed-keeps-its-code-and-message](../../../conformance/14-standard-library/grpc-failed-keeps-its-code-and-message.kav) | fails | failure | Covered by conformance: the client's call fails with `Status` |
| [conformance: grpc-status-messages-are-percent-encoded](../../../conformance/14-standard-library/grpc-status-messages-are-percent-encoded.kav) | edges | positive | Covered by conformance: CR, LF and `%` on the wire |
| n/a | chain | | A `GrpcReply` has no methods: it is returned or matched |
| n/a | stages | | no capability, and no `require` the compiler can check against a value known while compiling (7.7): it gives the same result at every stage |
