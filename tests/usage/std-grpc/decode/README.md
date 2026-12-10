# std.grpc.decode

`grpc.decode<T>(data) -> T ! GrpcError` reads a Protocol Buffers message into a `T`, by the same rules as `grpc.encode`. A field missing from the message decodes as `none`, its default, or the type's zero value; a message that isn't one of a `T` fails with `BadMessage`. It needs no capability ([spec 14.14](../../../../docs/spec/14-standard-library/14-grpc.md)).

| Case | Category | Check | About |
|---|---|---|---|
| [basic-decode-a-count](basic-decode-a-count.kav) | basic | positive | `08 2a` is `n = 42` |
| [forms-named-arguments.cases.toml](../forms-named-arguments.cases.toml) | forms | positive, 1 row | by name, its type written out: row `decode` |
| n/a | layout | | made by the tool from the other cases (format.md); no line break changes what the call means |
| [inputs.cases.toml](inputs.cases.toml) | inputs | positive, 5 rows | Listed bytes, a variable, a lambda's result, `encode`'s result, a slice |
| [types-record-shapes.cases.toml](../types-record-shapes.cases.toml) | types | positive, 1 row | `T` a record of another shape: row `decode` |
| [nest-in-a-condition](nest-in-a-condition.kav) | nest | positive | Inside an `if`, with `catch` |
| [chain-decode-list-and-sum](chain-decode-list-and-sum.kav) | chain | positive | A packed list summed |
| [places-in-a-lambda.cases.toml](../places-in-a-lambda.cases.toml) | places | positive, 1 row | inside a lambda `map` runs: row `decode` |
| [mix-a-handler-with-match.cases.toml](../mix-a-handler-with-match.cases.toml) | mix | positive, 1 row | picked by `if` or `match` in a handler, each reply matched in a `for` loop: row `decode` |
| [mix-a-handler-with-optional-fields.cases.toml](../mix-a-handler-with-optional-fields.cases.toml) | mix | positive, 1 row | in a handler for a record with an optional field and a limit from a module constant; each reply matched with a guard and decoded with a `catch` fallback: row `decode` |
| [edges-missing-fields](edges-missing-fields.kav) | edges | positive | Default, `none` and zero for an empty message |
| [conformance: grpc-fields-added-at-the-end-keep-old-sides-working](../../../conformance/14-standard-library/grpc-fields-added-at-the-end-keep-old-sides-working.kav) | edges | positive | Covered by conformance: fields added at the end |
| [misuse-result-without-try](misuse-result-without-try.kav) | misuse | negative | The result used without `try` |
| [fails.cases.toml](fails.cases.toml) | fails | failure, 2 rows | Text past the end, a cut length |
| [conformance: grpc-messages-that-dont-decode-are-bad-message](../../../conformance/14-standard-library/grpc-messages-that-dont-decode-are-bad-message.kav) | fails | failure | Covered by conformance: a number cut off, another type |
| [recipes-skip-broken-messages](recipes-skip-broken-messages.kav) | recipes | positive | Saved readings decoded, the broken one counted and skipped |
| [recipes-a-batch-from-another-service](recipes-a-batch-from-another-service.kav) | recipes | positive | packed ids from another service; a missing optional is none |
| [recipes-messages-inside-json-events](recipes-messages-inside-json-events.kav) | recipes | positive | messages as base64 inside JSON events, by kind |
| n/a | stages | | no capability, and no `require` the compiler can check against a value known while compiling (7.7): it gives the same result at every stage |
