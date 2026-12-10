# bytes.push_svarint

`b.push_svarint(n: Int)`: adds `n` in signed LEB128 to the end of `b`, in place; `b` is a `let`. Spec [2.13](../../../../docs/spec/02-types/13-bytes.md).

Conformance: [bytes-push-signed-varints](../../../conformance/02-types/bytes-push-signed-varints.kav).

| Case | Category | Check | About |
|---|---|---|---|
| [basic-minus-one](basic-minus-one.kav) | basic | positive | push_svarint adds a number in signed LEB128: -1 is the one byte 7f. |
| n/a | forms | | One form: `b.push_svarint(n)` |
| n/a | layout | | Made by the tool from the other cases; no line break changes what it means |
| [inputs-from-a-loop](inputs-from-a-loop.kav) | inputs | positive | push_svarint takes the differences between readings worked out in a loop. |
| n/a | types | | It takes an `Int` only, as misuse-float-number shows |
| n/a | nest | | It gives nothing, so it can't be used inside an expression |
| n/a | chain | | It gives nothing, so nothing can follow it |
| n/a | places | | A method call works the same wherever it is written; the inputs and recipes cases put it in functions and loops |
| [mix-with-push-varint](mix-with-push-varint.kav) | mix | positive | push_svarint and push_varint add to the same Bytes, and read_svarint reads at next. |
| [mix-with-loops-and-records.cases.toml](mix-with-loops-and-records.cases.toml) | mix | positive, 5 rows | push_svarint in loops over a list and a dict keyed by text, read back in a while loop, in a record method, and of a value a match chose |
| [edges.cases.toml](edges.cases.toml) | edges | positive, 5 rows | push_svarint of numbers at the edges of one and two bytes. |
| [misuse-float-number](misuse-float-number.kav) | misuse | negative | push_svarint takes an Int, not a Float. |
| n/a | fails | | It never fails: every `Int` has a signed LEB128 form |
| [recipes-delta-encode-times](recipes-delta-encode-times.kav) | recipes | positive | Store times as the signed differences between them, which take fewer bytes. |
| [recipes-store-temperature-changes](recipes-store-temperature-changes.kav) | recipes | positive | Store a day's temperatures, in tenths of a degree, as signed changes from the one before. |
| [recipes-list-with-a-count](recipes-list-with-a-count.kav) | recipes | positive | Write a list of signed numbers as a varint count followed by each number, so a reader knows where it ends. |
| n/a | stages | | The spec gives it no check while compiling: the same values give the same result at every stage |
