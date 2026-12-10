# std.grpc.reply

`grpc.reply<T>(value) -> GrpcReply` makes a handler's answer holding `value`: `GrpcReply.Message(data)`, `data` the value as Protocol Buffers. It needs no capability ([spec 14.14](../../../../docs/spec/14-standard-library/14-grpc.md)).

| Case | Category | Check | About |
|---|---|---|---|
| [basic-reply-with-a-record](basic-reply-with-a-record.kav) | basic | positive | A record's message, decoded back |
| [conformance: grpc-calls-from-types](../../../conformance/14-standard-library/grpc-calls-from-types.kav) | basic | positive | Covered by conformance: over the network |
| [forms-named-arguments.cases.toml](../forms-named-arguments.cases.toml) | forms | positive, 1 row | by name, its type written out: row `reply` |
| n/a | layout | | made by the tool from the other cases (format.md); no line break changes what the call means |
| [inputs.cases.toml](inputs.cases.toml) | inputs | positive, 3 rows | A literal, a variable, a record built from a list |
| [types-record-shapes.cases.toml](../types-record-shapes.cases.toml) | types | positive, 1 row | `T` a record of another shape: row `reply` |
| [nest-in-an-if](nest-in-an-if.kav) | nest | positive | One branch of a handler's `if` |
| n/a | chain | | A `GrpcReply` has no methods: it is returned or matched |
| [places-in-a-lambda.cases.toml](../places-in-a-lambda.cases.toml) | places | positive, 1 row | inside a lambda `map` runs: row `reply` |
| [mix-a-handler-with-match.cases.toml](../mix-a-handler-with-match.cases.toml) | mix | positive, 1 row | picked by `if` or `match` in a handler, each reply matched in a `for` loop: row `reply` |
| [mix-a-handler-with-optional-fields.cases.toml](../mix-a-handler-with-optional-fields.cases.toml) | mix | positive, 1 row | in a handler for a record with an optional field and a limit from a module constant; each reply matched with a guard and decoded with a `catch` fallback: row `reply` |
| [edges-only-none-fields](edges-only-none-fields.kav) | edges | positive | A record holding only `none` is an empty message |
| [misuse-reply-kept-as-bytes](misuse-reply-kept-as-bytes.kav) | misuse | negative | The reply kept as `Bytes` |
| n/a | fails | | `reply` can't fail |
| [recipes-look-up-a-user](recipes-look-up-a-user.kav) | recipes | positive | A user found, or `NOT_FOUND` |
| [recipes-an-order-state-as-a-union](recipes-an-order-state-as-a-union.kav) | recipes | positive | a union field sent as a oneof, matched by the client |
| [recipes-a-product-with-nested-fields](recipes-a-product-with-nested-fields.kav) | recipes | positive | a nested record and a list in the reply |
| n/a | stages | | no capability, and no `require` the compiler can check against a value known while compiling (7.7): it gives the same result at every stage |
