# bytes.read_varint

`b.read_varint(at: Int) -> (value: UInt64, next: Int)?`: the unsigned LEB128 number at `at`, and where the bytes after it start. Spec [2.13](../../../../docs/spec/02-types/13-bytes.md).

Conformance: [bytes-read-varints](../../../conformance/02-types/bytes-read-varints.kav).

| Case | Category | Check | About |
|---|---|---|---|
| [basic-two-bytes](basic-two-bytes.kav) | basic | positive | read_varint reads an unsigned LEB128 number: 172 2 is 300. |
| n/a | forms | | One form: `b.read_varint(at)` |
| n/a | layout | | Made by the tool from the other cases; no line break changes what it means |
| [inputs-place-from-a-loop](inputs-place-from-a-loop.kav) | inputs | positive | read_varint takes its place from a variable, moving to next after each number. |
| n/a | types | | It takes and gives fixed types; a `Bytes<len: n>` goes where `Bytes` does, as declare-fixed.cases.toml shows |
| [nest-in-arithmetic](nest-in-arithmetic.kav) | nest | positive | The value read_varint gives is widened and doubled. |
| [chain-after-slice](chain-after-slice.kav) | chain | positive | read_varint reads a slice that starts at the number. |
| n/a | places | | A method call works the same wherever it is written; the inputs and recipes cases put it in functions and loops |
| [mix-with-loops-and-matches.cases.toml](mix-with-loops-and-matches.cases.toml) | mix | positive, 5 rows | read_varint of lengths in a while loop, in a match with a guard, through `?.` in lambdas, of zigzag numbers, and in a template |
| [edges.cases.toml](edges.cases.toml) | edges | positive, 5 rows | one row per case; each row says what it shows |
| [misuse-text-place](misuse-text-place.kav) | misuse | negative | read_varint takes the place as an Int. |
| n/a | fails | | It never fails: a number past the end or past 64 bits gives `none` |
| [recipes-round-trip-a-list](recipes-round-trip-a-list.kav) | recipes | positive | Write a list of numbers as varints and read them all back. |
| [recipes-read-protobuf-fields](recipes-read-protobuf-fields.kav) | recipes | positive | Read the fields of a Protocol Buffers message: each key's field number and wire type, then its value. |
| [recipes-length-prefixed-records](recipes-length-prefixed-records.kav) | recipes | positive | Read records stored one after another, each after a varint giving its length. |
| n/a | stages | | The spec gives it no check while compiling: the same values give the same result at every stage |
