# bytes

Raw data: the `Bytes` type, its fixed-length form `Bytes<len: n>`, its methods and `+` ([2.13](../../../docs/spec/02-types/13-bytes.md)), and indexing and slicing ([2.19](../../../docs/spec/02-types/19-indexing-and-slicing.md)). Text to bytes, `s.bytes()`, is in [string/bytes](../string/bytes/README.md). Conformance has a literal item past 255 refused ([bytes-are-made-from-uint8-values](../../conformance/02-types/bytes-are-made-from-uint8-values.kav)), a list literal's fixed length ([bytes-of-a-list-literal-have-its-length](../../conformance/02-types/bytes-of-a-list-literal-have-its-length.kav)) and text joined to bytes refused ([bytes-join-only-with-bytes](../../conformance/02-types/bytes-join-only-with-bytes.kav)).

## Dimensions

| File | Dimension | Check |
|---|---|---|
| [convert-fails.cases.toml](convert-fails.cases.toml) | convert | positive, 4 rows |
| [convert-fixed.matrix.toml](convert-fixed.matrix.toml) | convert | positive, full |
| [convert.cases.toml](convert.cases.toml) | convert | positive, 6 rows |
| [declare-fixed.cases.toml](declare-fixed.cases.toml) | declare | positive, 6 rows |
| [declare-refused.cases.toml](declare-refused.cases.toml) | declare | negative, 3 rows |
| [declare.matrix.toml](declare.matrix.toml) | declare | positive, matrix |
| [declare-a-length-known-while-running](declare-a-length-known-while-running.kav) | declare | negative | a length taken from a parameter |
| [limits.cases.toml](limits.cases.toml) | limits | positive, 5 rows |
| [limits-fixed-past.cases.toml](limits-fixed-past.cases.toml) | limits | negative, 5 rows |
| [limits-fixed-index-past.cases.toml](limits-fixed-index-past.cases.toml) | limits | negative, 4 rows |
| [literals.cases.toml](literals.cases.toml) | literals | positive, 7 rows |
| [ops-refused.cases.toml](ops-refused.cases.toml) | ops | negative, 3 rows |
| [ops.cases.toml](ops.cases.toml) | ops | positive, 9 rows |

## Items

| Item | Positive | Negative | Failure | Files |
|---|---|---|---|---|
| [bytes.as_list](as-list/README.md) | 8 | 1 | 0 | 7 |
| [bytes.crc32c](crc32c/README.md) | 8 | 1 | 0 | 7 |
| [bytes.get](get/README.md) | 8 | 1 | 0 | 7 |
| [bytes.index_of](index-of/README.md) | 10 | 1 | 0 | 7 |
| [bytes.index](index/README.md) | 8 | 2 | 1 | 9 |
| [bytes.is_empty](is-empty/README.md) | 8 | 1 | 0 | 7 |
| [bytes.len](len/README.md) | 10 | 1 | 0 | 7 |
| [bytes.of_list](of-list/README.md) | 8 | 1 | 0 | 7 |
| [bytes.of](of/README.md) | 10 | 1 | 0 | 7 |
| [bytes.plus](plus/README.md) | 39 | 2 | 0 | 13 |
| [bytes.push_svarint](push-svarint/README.md) | 9 | 1 | 0 | 6 |
| [bytes.push_varint](push-varint/README.md) | 8 | 1 | 0 | 6 |
| [bytes.read_svarint](read-svarint/README.md) | 9 | 1 | 0 | 7 |
| [bytes.read_varint](read-varint/README.md) | 10 | 1 | 0 | 7 |
| [bytes.read](read/README.md) | 10 | 1 | 0 | 7 |
| [bytes.slice](slice/README.md) | 10 | 2 | 1 | 9 |
| [bytes.text](text/README.md) | 10 | 1 | 0 | 7 |
| [bytes.to_list](to-list/README.md) | 8 | 1 | 0 | 7 |
| [bytes.write](write/README.md) | 6 | 1 | 1 | 6 |
| [bytes.xxhash64](xxhash64/README.md) | 7 | 1 | 0 | 7 |
