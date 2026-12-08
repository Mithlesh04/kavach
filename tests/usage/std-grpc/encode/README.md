# std.grpc.encode

`grpc.encode<T>(value) -> Bytes` writes `value` as a Protocol Buffers message: field `n` of a record is its `n`th declared field, `Int` and the sized integers are `int64` (`uint64` for `UInt64`), `Bool` is `bool`, `String` is `string`, a list is `repeated` (packed for numbers and booleans), and an optional is left out when it is `none`. A zero value (`0`, `false`, `""`, an empty list or dict) is left out too, as proto3 does, unless the field is optional or has another default. It needs no capability ([spec 14.14](../../../../docs/spec/14-standard-library/14-grpc.md)).

| Case | Category | Check | About |
|---|---|---|---|
| [basic-encode-a-count](basic-encode-a-count.kav) | basic | positive | `n = 1` is `08 01` |
| [types.cases.toml](types.cases.toml) | types | positive, 6 rows | Int, Int8, Bool, String, packed Ints and Bools |
| [nest-length-in-print](nest-length-in-print.kav) | nest | positive | The size read in place |
| [chain-encode-decode-add](chain-encode-decode-add.kav) | chain | positive | Encoded, decoded, used |
| [edges.cases.toml](edges.cases.toml) | edges | positive, 5 rows | Field order, `none` left out, the largest `UInt64`, -1 as `int64`, text past ASCII |
| [edges-zero-values.cases.toml](edges-zero-values.cases.toml) | edges | positive, 7 rows | Zero values left out; an optional zero written |
| [edges-zero-with-another-default](edges-zero-with-another-default.kav) | edges | positive | `0` in a field whose default is `1` is written |
| [misuse-message-as-text](misuse-message-as-text.kav) | misuse | negative | The `Bytes` kept as `String` |
| [places-in-a-test](places-in-a-test.kav) | places | positive | Inside a `test` block |
| [recipes-check-a-batch-size](recipes-check-a-batch-size.kav) | recipes | positive | A batch of orders checked against a size limit |
| [conformance: grpc-messages-are-protocol-buffers](../../../conformance/14-standard-library/grpc-messages-are-protocol-buffers.kav) | edges | positive | Covered by conformance: the encoding guide's examples, `Float` |
| [conformance: grpc-unions-are-oneof-messages](../../../conformance/14-standard-library/grpc-unions-are-oneof-messages.kav) | edges | positive | Covered by conformance: unions |
| [conformance: grpc-maps-use-entry-messages](../../../conformance/14-standard-library/grpc-maps-use-entry-messages.kav) | edges | positive | Covered by conformance: dicts |
| [conformance: grpc-hides-secret-fields](../../../conformance/14-standard-library/grpc-hides-secret-fields.kav) | edges | positive | Covered by conformance: `secret` fields |
| n/a | fails | | `encode` can't fail |
| n/a | inputs | | The value is passed as `decode`'s and `call`'s inputs show |
| n/a | stages | | no capability, and no `require` the compiler can check against a value known while compiling (7.7): it gives the same result at every stage; a `secret` field is written `"<secret>"` at every stage (8.7) |
