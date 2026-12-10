# bytes.read_svarint

`b.read_svarint(at: Int) -> (value: Int, next: Int)?`: the signed LEB128 number at `at`, and where the bytes after it start. Spec [2.13](../../../../docs/spec/02-types/13-bytes.md).

Conformance: [bytes-read-signed-varints](../../../conformance/02-types/bytes-read-signed-varints.kav).

| Case | Category | Check | About |
|---|---|---|---|
| [basic-two-bytes](basic-two-bytes.kav) | basic | positive | read_svarint reads a signed LEB128 number: 192 0 is 64. |
| n/a | forms | | One form: `b.read_svarint(at)` |
| n/a | layout | | Made by the tool from the other cases; no line break changes what it means |
| [inputs-parameter](inputs-parameter.kav) | inputs | positive | read_svarint takes its place from a parameter. |
| n/a | types | | It takes and gives fixed types; a `Bytes<len: n>` goes where `Bytes` does, as declare-fixed.cases.toml shows |
| [nest-in-a-comparison](nest-in-a-comparison.kav) | nest | positive | The value read_svarint gives is used in a comparison. |
| [chain-after-push](chain-after-push.kav) | chain | positive | read_svarint reads back what push_svarint wrote. |
| [chain-after-both-pushes](chain-after-both-pushes.kav) | chain | positive | Bytes from push_varint and push_svarint read back as whole records, value first. |
| n/a | places | | A method call works the same wherever it is written; the inputs and recipes cases put it in functions and loops |
| [mix-with-loops-and-matches.cases.toml](mix-with-loops-and-matches.cases.toml) | mix | positive, 4 rows | read_svarint in a while loop then summed, in a match with a guard, through `?.` in a dict keyed by text, and in a lambda |
| [edges.cases.toml](edges.cases.toml) | edges | positive, 4 rows | one row per case; each row says what it shows |
| [misuse-no-place](misuse-no-place.kav) | misuse | negative | read_svarint needs the place to read from. |
| n/a | fails | | It never fails: a number past the end or past 64 bits gives `none` |
| [recipes-decode-deltas](recipes-decode-deltas.kav) | recipes | positive | Turn stored signed differences back into positions. |
| [recipes-read-a-counted-list](recipes-read-a-counted-list.kav) | recipes | positive | Read back a list of signed numbers stored as a varint count followed by the numbers. |
| [recipes-replay-balance-changes](recipes-replay-balance-changes.kav) | recipes | positive | Replay an account's stored balance changes, stopping where the data was cut off. |
| n/a | stages | | The spec gives it no check while compiling: the same values give the same result at every stage |
