# bytes.len

`b.len() -> Int`: how many bytes `b` holds. Spec [2.13](../../../../docs/spec/02-types/13-bytes.md).

Conformance: [bytes-hold-raw-data](../../../conformance/02-types/bytes-hold-raw-data.kav).

| Case | Category | Check | About |
|---|---|---|---|
| [basic-count-bytes](basic-count-bytes.kav) | basic | positive | len gives how many bytes there are. |
| n/a | forms | | One form: `b.len()` |
| n/a | layout | | Made by the tool from the other cases; no line break changes what it means |
| [inputs-parameter](inputs-parameter.kav) | inputs | positive | len works on Bytes given to a function, from a list and from text. |
| n/a | types | | It takes and gives fixed types; a `Bytes<len: n>` goes where `Bytes` does, as declare-fixed.cases.toml shows |
| [nest-in-a-condition](nest-in-a-condition.kav) | nest | positive | len is compared inside an if to check a message's size. |
| [chain-after-join](chain-after-join.kav) | chain | positive | len counts the bytes that + joined. |
| n/a | places | | A method call works the same wherever it is written; the inputs and recipes cases put it in functions and loops |
| [mix-with-text-and-control-flow.cases.toml](mix-with-text-and-control-flow.cases.toml) | mix | positive, 8 rows | len for each line and word, in a match guard, in lambdas, a record method, a function that fails, a named argument and a module constant |
| [edges.cases.toml](edges.cases.toml) | edges | positive, 5 rows | one row per case; each row says what it shows |
| [misuse-len-as-a-function](misuse-len-as-a-function.kav) | misuse | negative | len is a method: len(data), as Python writes it, isn't Kavach. |
| n/a | fails | | It never fails |
| [recipes-count-packets](recipes-count-packets.kav) | recipes | positive | Work out how many packets of at most 4 bytes a message needs. |
| [recipes-pack-messages-into-frames](recipes-pack-messages-into-frames.kav) | recipes | positive | Pack messages into frames of at most 16 bytes, starting a new frame when the next one doesn't fit. |
| [recipes-upload-summary](recipes-upload-summary.kav) | recipes | positive | Summarize an upload: how many files, how many bytes in all, and the largest file. |
| n/a | stages | | The spec gives it no check while compiling: the same values give the same result at every stage |
