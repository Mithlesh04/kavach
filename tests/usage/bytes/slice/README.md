# bytes.slice

`b[start:end:step]`: a slice, as new `Bytes`; positions past the end are clamped. Spec [2.13](../../../../docs/spec/02-types/13-bytes.md), [2.19](../../../../docs/spec/02-types/19-indexing-and-slicing.md).

Conformance: [bytes-get-and-slice-at-the-edges](../../../conformance/02-types/bytes-get-and-slice-at-the-edges.kav).

| Case | Category | Check | About |
|---|---|---|---|
| [basic-middle](basic-middle.kav) | basic | positive | b[start:end] gives the bytes from start up to, not including, end. |
| n/a | forms | | Each part may be left out: `b[1:]`, `b[:#1]`, `b[::-1]` are in the edges rows |
| n/a | layout | | Made by the tool from the other cases; no line break changes what it means |
| [inputs-variable-ends](inputs-variable-ends.kav) | inputs | positive | The ends of a slice come from variables, to cut a header from a body. |
| n/a | types | | It takes and gives fixed types; a `Bytes<len: n>` goes where `Bytes` does, as declare-fixed.cases.toml shows |
| [nest-in-a-comparison](nest-in-a-comparison.kav) | nest | positive | A slice is compared with == to check a file's magic number. |
| [chain-then-to-list](chain-then-to-list.kav) | chain | positive | to_list works on a slice. |
| n/a | places | | A slice works the same wherever it is written; the inputs and recipes cases put it in functions and loops |
| [mix-with-lines-and-records.cases.toml](mix-with-lines-and-records.cases.toml) | mix | positive, 7 rows | slices of each line, chunks a lambda picks, compared in an if chain, in a record method, in a dict keyed by text, reversed, and cut at a named argument |
| [edges.cases.toml](edges.cases.toml) | edges | positive, 5 rows | one row per case; each row says what it shows |
| [misuse-byte-as-end](misuse-byte-as-end.kav) | misuse | negative | The parts of a slice are Ints: a byte read from the data is widened first. |
| [fails-step-worked-out-zero](fails-step-worked-out-zero.kav) | fails | failure | A step worked out to 0 panics when the slice runs. |
| [recipes-cut-fixed-fields](recipes-cut-fixed-fields.kav) | recipes | positive | Cut a record of fixed-width fields into its parts. |
| [recipes-split-into-packets](recipes-split-into-packets.kav) | recipes | positive | Cut a message into packets of at most four bytes, each numbered, for a small radio link. |
| [recipes-strip-a-byte-order-mark](recipes-strip-a-byte-order-mark.kav) | recipes | positive | Drop the UTF-8 byte order mark some editors put at the start of a CSV file before reading its text. |
| [stages-written-step-zero](stages-written-step-zero.kav) | stages | negative | A written step of 0 is refused while compiling; worked out, it panics (fails-step-worked-out-zero). |
