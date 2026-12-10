# bytes.to_list

`b.to_list() -> [UInt8]`: the bytes as a list. Spec [2.13](../../../../docs/spec/02-types/13-bytes.md).

| Case | Category | Check | About |
|---|---|---|---|
| [basic-two-bytes](basic-two-bytes.kav) | basic | positive | to_list gives the bytes as a list of UInt8. |
| n/a | forms | | One form: `b.to_list()` |
| n/a | layout | | Made by the tool from the other cases; no line break changes what it means |
| [inputs-parameter](inputs-parameter.kav) | inputs | positive | to_list works on Bytes given to a function. |
| n/a | types | | It takes and gives fixed types; a `Bytes<len: n>` goes where `Bytes` does, as declare-fixed.cases.toml shows |
| [nest-in-a-sum](nest-in-a-sum.kav) | nest | positive | to_list's numbers are widened and added inside sum. |
| [chain-then-map](chain-then-map.kav) | chain | positive | map works on the list to_list gives. |
| n/a | places | | A method call works the same wherever it is written; the inputs and recipes cases put it in functions and loops |
| [mix-with-lambdas-and-words.cases.toml](mix-with-lambdas-and-words.cases.toml) | mix | positive, 7 rows | to_list in lambdas given to map, any, all, sum and count, in a match inside a lambda, in a dict keyed by text, sorted, and in a generic function |
| [edges.cases.toml](edges.cases.toml) | edges | positive, 3 rows | one row per case; each row says what it shows |
| [misuse-list-of-int](misuse-list-of-int.kav) | misuse | negative | to_list gives [UInt8], not [Int]: map widens each byte. |
| n/a | fails | | It never fails |
| [recipes-byte-values](recipes-byte-values.kav) | recipes | positive | Show the byte values of a text, separated by spaces. |
| [recipes-xor-check](recipes-xor-check.kav) | recipes | positive | Work out the XOR of every byte of each frame, a check some serial devices use. |
| [recipes-byte-frequencies](recipes-byte-frequencies.kav) | recipes | positive | Count how often each byte value appears in some data, the first step of a compressor. |
| n/a | stages | | The spec gives it no check while compiling: the same values give the same result at every stage |
