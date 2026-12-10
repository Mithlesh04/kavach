# bytes.index

`b[i]` and `b[#k]`: byte `i`, or `k` from the end, as a `UInt8`; out of range panics. Spec [2.13](../../../../docs/spec/02-types/13-bytes.md), [2.19](../../../../docs/spec/02-types/19-indexing-and-slicing.md).

Conformance: [a-byte-is-a-uint8](../../../conformance/02-types/a-byte-is-a-uint8.kav), [bytes-index-out-of-range-panics](../../../conformance/02-types/bytes-index-out-of-range-panics.kav), [bytes-cannot-change](../../../conformance/02-types/bytes-cannot-change.kav).

| Case | Category | Check | About |
|---|---|---|---|
| [basic-first-byte](basic-first-byte.kav) | basic | positive | b[i] gives byte i as a UInt8. |
| n/a | forms | | `b[i]` and `b[#k]` are both in inputs-computed-and-from-end |
| n/a | layout | | Made by the tool from the other cases; no line break changes what it means |
| [inputs-computed-and-from-end](inputs-computed-and-from-end.kav) | inputs | positive | The index is worked out from len, or counted from the end with #. |
| n/a | types | | It takes and gives fixed types; a `Bytes<len: n>` goes where `Bytes` does, as declare-fixed.cases.toml shows |
| [nest-in-arithmetic](nest-in-arithmetic.kav) | nest | positive | Two bytes read by index are widened to Int and added. |
| [chain-after-bytes](chain-after-bytes.kav) | chain | positive | An index reads a byte of what bytes gives. |
| n/a | places | | An index works the same wherever it is written; the inputs and recipes cases put it in functions and loops |
| [mix-with-words-and-matches.cases.toml](mix-with-words-and-matches.cases.toml) | mix | positive, 6 rows | an index into each word in a template, matched on values and ranges, in lambdas, in record methods, and after a check that stops early |
| [edges.cases.toml](edges.cases.toml) | edges | positive, 3 rows | one row per case; each row says what it shows |
| [misuse-compare-with-char](misuse-compare-with-char.kav) | misuse | negative | A byte is a UInt8, so it is compared with a number, not a Char. |
| [fails-past-the-end](fails-past-the-end.kav) | fails | failure | An index worked out past the end panics. |
| [recipes-read-a-port](recipes-read-a-port.kav) | recipes | positive | Read a big-endian port number from the two bytes of a header. |
| [recipes-read-an-ipv4-header](recipes-read-an-ipv4-header.kav) | recipes | positive | Read the version, header length and packet length from the first bytes of an IP packet. |
| [recipes-trailing-sum-byte](recipes-trailing-sum-byte.kav) | recipes | positive | Check frames whose last byte is the sum of the others, cut to one byte. |
| [stages-written-index-past-fixed-length](stages-written-index-past-fixed-length.kav) | stages | negative | An index written past a Bytes<len: n> is refused while compiling; worked out, it panics (fails-past-the-end). |
