# bytes.text

`b.text() -> String?` and `b.text(start, end) -> String?`: the bytes as UTF-8 text, or `none` when they aren't valid UTF-8. Spec [2.13](../../../../docs/spec/02-types/13-bytes.md).

Conformance: [bytes-text-of-a-range](../../../conformance/02-types/bytes-text-of-a-range.kav).

| Case | Category | Check | About |
|---|---|---|---|
| [basic-ascii](basic-ascii.kav) | basic | positive | text reads UTF-8 bytes as text, or gives none. |
| n/a | forms | | `b.text()` and `b.text(start, end)` are both in inputs-parameter-and-range |
| n/a | layout | | Made by the tool from the other cases; no line break changes what it means |
| [inputs-parameter-and-range](inputs-parameter-and-range.kav) | inputs | positive | text reads Bytes given to a function, and text(start, end) reads part of them. |
| n/a | types | | It takes and gives fixed types; a `Bytes<len: n>` goes where `Bytes` does, as declare-fixed.cases.toml shows |
| [nest-in-if-let](nest-in-if-let.kav) | nest | positive | text is the value an if let takes apart. |
| [chain-after-slice](chain-after-slice.kav) | chain | positive | text reads a slice of bytes. |
| n/a | places | | A method call works the same wherever it is written; the inputs and recipes cases put it in functions and loops |
| [mix-with-matches-and-errors.cases.toml](mix-with-matches-and-errors.cases.toml) | mix | positive, 7 rows | text for each packet, through if let and a match on the text, in a function that fails, of ranges in a dict keyed by text, in lambdas, and in a record method |
| [edges.cases.toml](edges.cases.toml) | edges | positive, 5 rows | one row per case; each row says what it shows |
| [misuse-optional-as-string](misuse-optional-as-string.kav) | misuse | negative | text gives a String?, so it needs a default where a String is wanted. |
| n/a | fails | | It never fails: bytes that aren't UTF-8 give `none` |
| [recipes-show-a-buffer](recipes-show-a-buffer.kav) | recipes | positive | Show a received buffer as text, or say how many bytes of binary it holds. |
| [recipes-show-text-or-hex](recipes-show-text-or-hex.kav) | recipes | positive | Show each received field as text when it is valid UTF-8, and as hex bytes when it isn't. |
| [recipes-zero-padded-name-fields](recipes-zero-padded-name-fields.kav) | recipes | positive | Read a record whose name fields are padded with zero bytes to 8 bytes each, as C structs store them. |
| n/a | stages | | The spec gives it no check while compiling: the same values give the same result at every stage |
