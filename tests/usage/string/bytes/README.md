# string.bytes

`s.bytes() -> Bytes`: the text `s` as UTF-8 bytes. Spec [2.13](../../../../docs/spec/02-types/13-bytes.md).

Conformance: [bytes-hold-raw-data](../../../conformance/02-types/bytes-hold-raw-data.kav).

| Case | Category | Check | About |
|---|---|---|---|
| [basic-ascii](basic-ascii.kav) | basic | positive | bytes gives the text as UTF-8 Bytes, printed in hexadecimal. |
| n/a | forms | | One way to write it: a method call |
| n/a | layout | | Made by the tool from the other cases; no line break changes what it means |
| [inputs-parameter](inputs-parameter.kav) | inputs | positive | bytes measures a parameter's size in bytes, which differs from its length in characters. |
| n/a | types | | It takes and gives fixed types, with no generics |
| [nest-in-a-join](nest-in-a-join.kav) | nest | positive | The bytes of two texts are joined with +. |
| [chain-then-to-list](chain-then-to-list.kav) | chain | positive | to_list after bytes gives the UTF-8 bytes of an accented letter. |
| n/a | places | | It works the same wherever it is written; the recipes case puts it in a function |
| [mix-loops-records-and-errors.cases.toml](mix-loops-records-and-errors.cases.toml) | mix | positive, 5 rows | bytes in a loop over lines, a match guard on words, a dict keyed by text, a lambda in sum, and an error that carries the size |
| [edges.cases.toml](edges.cases.toml) | edges | positive, 4 rows | one row per case; each row says what it shows |
| [misuse-text-as-bytes](misuse-text-as-bytes.kav) | misuse | negative | Text is not Bytes: bytes() turns it into them. |
| n/a | fails | | It never fails: all text is UTF-8 (2.13) |
| [recipes-fits-a-byte-limit](recipes-fits-a-byte-limit.kav) | recipes | positive | Check that a message fits a limit counted in bytes, not characters. |
| [recipes-note-sizes](recipes-note-sizes.kav) | recipes | positive | Report how many bytes each note's text takes in UTF-8, and how many more than its characters. |
| [recipes-cut-to-a-byte-limit](recipes-cut-to-a-byte-limit.kav) | recipes | positive | Cut a name to fit a column limited in bytes, never splitting a character. |
| n/a | stages | | The spec gives no check while compiling for it (2.13) |
