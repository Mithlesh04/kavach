# std.grpc.reply

`grpc.reply<T>(value) -> GrpcReply` makes a handler's answer holding `value`: `GrpcReply.Message(data)`, `data` the value as Protocol Buffers. It needs no capability ([spec 14.14](../../../../docs/spec/14-standard-library/14-grpc.md)).

| Case | Category | Check | About |
|---|---|---|---|
| [basic-reply-with-a-record](basic-reply-with-a-record.kav) | basic | positive | A record's message, decoded back |
| [inputs.cases.toml](inputs.cases.toml) | inputs | positive, 3 rows | A literal, a variable, a record built from a list |
| [nest-in-an-if](nest-in-an-if.kav) | nest | positive | One branch of a handler's `if` |
| [edges-only-none-fields](edges-only-none-fields.kav) | edges | positive | A record holding only `none` is an empty message |
| [misuse-reply-kept-as-bytes](misuse-reply-kept-as-bytes.kav) | misuse | negative | The reply kept as `Bytes` |
| [recipes-look-up-a-user](recipes-look-up-a-user.kav) | recipes | positive | A user found, or `NOT_FOUND` |
| [conformance: grpc-calls-from-types](../../../conformance/14-standard-library/grpc-calls-from-types.kav) | basic | positive | Covered by conformance: over the network |
| n/a | chain | | A `GrpcReply` has no methods: it is returned or matched |
| n/a | fails | | `reply` can't fail |
| n/a | stages | | no capability, and no `require` the compiler can check against a value known while compiling (7.7): it gives the same result at every stage |
