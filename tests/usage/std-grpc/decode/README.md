# std.grpc.decode

`grpc.decode<T>(data) -> T ! GrpcError` reads a Protocol Buffers message into a `T`, by the same rules as `grpc.encode`. A field missing from the message decodes as `none`, its default, or the type's zero value; a message that isn't one of a `T` fails with `BadMessage`. It needs no capability ([spec 14.14](../../../../docs/spec/14-standard-library/14-grpc.md)).

| Case | Category | Check | About |
|---|---|---|---|
| [basic-decode-a-count](basic-decode-a-count.kav) | basic | positive | `08 2a` is `n = 42` |
| [inputs.cases.toml](inputs.cases.toml) | inputs | positive, 5 rows | Listed bytes, a variable, a lambda's result, `encode`'s result, a slice |
| [nest-in-a-condition](nest-in-a-condition.kav) | nest | positive | Inside an `if`, with `catch` |
| [chain-decode-list-and-sum](chain-decode-list-and-sum.kav) | chain | positive | A packed list summed |
| [edges-missing-fields](edges-missing-fields.kav) | edges | positive | Default, `none` and zero for an empty message |
| [misuse-result-without-try](misuse-result-without-try.kav) | misuse | negative | The result used without `try` |
| [fails.cases.toml](fails.cases.toml) | fails | failure, 2 rows | Text past the end, a cut length |
| [recipes-skip-broken-messages](recipes-skip-broken-messages.kav) | recipes | positive | Saved readings decoded, the broken one counted and skipped |
| [conformance: grpc-messages-that-dont-decode-are-bad-message](../../../conformance/14-standard-library/grpc-messages-that-dont-decode-are-bad-message.kav) | fails | failure | Covered by conformance: a number cut off, another type |
| [conformance: grpc-fields-added-at-the-end-keep-old-sides-working](../../../conformance/14-standard-library/grpc-fields-added-at-the-end-keep-old-sides-working.kav) | edges | positive | Covered by conformance: fields added at the end |
| n/a | stages | | no capability, and no `require` the compiler can check against a value known while compiling (7.7): it gives the same result at every stage |
