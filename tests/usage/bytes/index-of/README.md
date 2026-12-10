# bytes.index_of

`b.index_of(part: Bytes) -> Int?`: where `part` first appears in `b`, or `none`; an empty `part` is at 0. Spec [2.13](../../../../docs/spec/02-types/13-bytes.md).

Conformance: [bytes-index-of-finds-a-part](../../../conformance/02-types/bytes-index-of-finds-a-part.kav).

| Case | Category | Check | About |
|---|---|---|---|
| [basic-find-separator](basic-find-separator.kav) | basic | positive | index_of gives where a part first appears in the bytes. |
| n/a | forms | | One form: `b.index_of(part)` |
| n/a | layout | | Made by the tool from the other cases; no line break changes what it means |
| [inputs-parameter](inputs-parameter.kav) | inputs | positive | index_of takes its part from a parameter. |
| n/a | types | | It takes and gives fixed types; a `Bytes<len: n>` goes where `Bytes` does, as declare-fixed.cases.toml shows |
| [nest-in-a-slice](nest-in-a-slice.kav) | nest | positive | index_of's position ends a slice that takes the first line of a message. |
| [chain-after-slice](chain-after-slice.kav) | chain | positive | index_of works on a slice. |
| n/a | places | | A method call works the same wherever it is written; the inputs and recipes cases put it in functions and loops |
| [mix-with-lines-and-optionals.cases.toml](mix-with-lines-and-optionals.cases.toml) | mix | positive, 6 rows | index_of for each line through if let, in a match with a guard, with a dict keyed by text, in lambdas, after an optional chain, and in a while loop that splits |
| [edges.cases.toml](edges.cases.toml) | edges | positive, 5 rows | one row per case; each row says what it shows |
| [misuse-text-part](misuse-text-part.kav) | misuse | negative | index_of on Bytes takes Bytes, not text. |
| n/a | fails | | It never fails: a part not found gives `none` |
| [recipes-split-headers-from-body](recipes-split-headers-from-body.kav) | recipes | positive | Find the empty line that ends an HTTP response's headers, and read the body after it. |
| [recipes-zero-terminated-strings](recipes-zero-terminated-strings.kav) | recipes | positive | Read the zero-terminated strings packed one after another in a binary file. |
| [recipes-find-image-data](recipes-find-image-data.kav) | recipes | positive | Find where the image data chunk starts in each file, or say it has none. |
| n/a | stages | | The spec gives it no check while compiling: the same values give the same result at every stage |
