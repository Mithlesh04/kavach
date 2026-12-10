# bytes.is_empty

`b.is_empty() -> Bool`: whether `b` holds no bytes. Spec [2.13](../../../../docs/spec/02-types/13-bytes.md).

Conformance: [bytes-know-when-empty](../../../conformance/02-types/bytes-know-when-empty.kav).

| Case | Category | Check | About |
|---|---|---|---|
| [basic-no-bytes](basic-no-bytes.kav) | basic | positive | is_empty is true for Bytes with no bytes. |
| n/a | forms | | One form: `b.is_empty()` |
| n/a | layout | | Made by the tool from the other cases; no line break changes what it means |
| [inputs-parameter](inputs-parameter.kav) | inputs | positive | is_empty checks Bytes given to a function. |
| n/a | types | | It takes and gives fixed types; a `Bytes<len: n>` goes where `Bytes` does, as declare-fixed.cases.toml shows |
| [nest-in-a-filter](nest-in-a-filter.kav) | nest | positive | is_empty is the test inside a filter. |
| [chain-after-bytes](chain-after-bytes.kav) | chain | positive | is_empty works on what bytes gives for empty text. |
| n/a | places | | A method call works the same wherever it is written; the inputs and recipes cases put it in functions and loops |
| [mix-with-text-and-optionals.cases.toml](mix-with-text-and-optionals.cases.toml) | mix | positive, 7 rows | is_empty for each line, as a match guard, through dict get and `?.`, in lambdas, as a while condition, on an optional field, and in a require |
| [edges.cases.toml](edges.cases.toml) | edges | positive, 3 rows | one row per case; each row says what it shows |
| [misuse-extra-argument](misuse-extra-argument.kav) | misuse | negative | is_empty takes no argument. |
| n/a | fails | | It never fails |
| [recipes-skip-empty-chunks](recipes-skip-empty-chunks.kav) | recipes | positive | Add up the sizes of the chunks received, skipping empty ones. |
| [recipes-read-until-the-end-chunk](recipes-read-until-the-end-chunk.kav) | recipes | positive | Join the chunks of a streamed reply until the empty chunk that marks its end, as chunked HTTP does. |
| [recipes-filled-fields](recipes-filled-fields.kav) | recipes | positive | Show the filled fields of a binary form, skipping empty ones and marking ones that aren't text. |
| n/a | stages | | The spec gives it no check while compiling: the same values give the same result at every stage |
