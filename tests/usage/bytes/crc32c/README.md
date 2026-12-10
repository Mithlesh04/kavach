# bytes.crc32c

`b.crc32c() -> Int`: the CRC32C checksum (Castagnoli), in `0..2^32`. Spec [2.13](../../../../docs/spec/02-types/13-bytes.md).

Conformance: [bytes-crc32c-checksums](../../../conformance/02-types/bytes-crc32c-checksums.kav) has the published check values and the empty sum.

| Case | Category | Check | About |
|---|---|---|---|
| [basic-check-value](basic-check-value.kav) | basic | positive | crc32c gives the CRC32C checksum, here of the standard check text. |
| n/a | forms | | One form: `b.crc32c()` |
| n/a | layout | | Made by the tool from the other cases; no line break changes what it means |
| [inputs-slice-parameter](inputs-slice-parameter.kav) | inputs | positive | crc32c of a slice is the checksum of just those bytes. |
| n/a | types | | It takes and gives fixed types; a `Bytes<len: n>` goes where `Bytes` does, as declare-fixed.cases.toml shows |
| [nest-in-a-range-check](nest-in-a-range-check.kav) | nest | positive | crc32c is compared with the largest 32-bit number: it always fits. |
| [chain-lowest-byte](chain-lowest-byte.kav) | chain | positive | % works on the Int crc32c gives, keeping its lowest byte. |
| n/a | places | | A method call works the same wherever it is written; the inputs and recipes cases put it in functions and loops |
| [mix-with-lines-and-errors.cases.toml](mix-with-lines-and-errors.cases.toml) | mix | positive, 5 rows | crc32c of each line in a template, checked against a dict keyed by text, in a function that fails, in lambdas, and in a record field |
| [edges.cases.toml](edges.cases.toml) | edges | positive, 3 rows | one row per case; each row says what it shows |
| [misuse-on-text](misuse-on-text.kav) | misuse | negative | crc32c is a method of Bytes, not of text: turn text into bytes first. |
| n/a | fails | | It never fails: every `Bytes` has a checksum |
| [recipes-seal-and-check-a-packet](recipes-seal-and-check-a-packet.kav) | recipes | positive | Add a CRC32C to a packet's end, then check a packet against it. |
| [recipes-verify-downloaded-parts](recipes-verify-downloaded-parts.kav) | recipes | positive | Check each downloaded part of a file against the checksum the server sent with it. |
| [recipes-skip-repeated-messages](recipes-skip-repeated-messages.kav) | recipes | positive | Handle each message of a queue once, skipping repeats found by their checksum. |
| n/a | stages | | The spec gives it no check while compiling: the same values give the same result at every stage |
