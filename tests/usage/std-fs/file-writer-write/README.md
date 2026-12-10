# std.fs.FileWriter.write

`w.write(data) ! FsError` adds the `Bytes` `data` at the end of the file of a writer from `fs.create_writer`. Writes are gathered in memory and go to the file 64 KB at a time; after `finish`, `write` fails with `Failed(path, "finished")`. Text goes through `w.write_text` ([spec 14.3, Writing a file piece by piece](../../../../docs/spec/14-standard-library/03-fs.md#writing-a-file-piece-by-piece)).

| Case | Category | Check | About |
|---|---|---|---|
| [basic-two-pieces](basic-two-pieces.kav) | basic | positive | two pieces read back as one text |
| [forms-data-by-name](forms-data-by-name.kav) | forms | positive | by position and by the name `data` |
| n/a | layout | | made by the tool from the other cases (format.md); no line break changes what the call means |
| [inputs.cases.toml](inputs.cases.toml) | inputs | positive, 5 rows | `Bytes` from a list, a variable, joined with `+`, a slice, a number's bytes |
| n/a | types | | it takes only `Bytes` and gives nothing; text is `write_text`'s, and a list is refused in `misuse` |
| n/a | nest | | it gives no value, so it can't sit inside another expression |
| n/a | chain | | it gives no value to chain on |
| [places-in-a-match-arm](places-in-a-match-arm.kav) | places | positive | in the arms of a `match` |
| [mix-while-until-enough](mix-while-until-enough.kav) | mix | positive | in a `while` loop until enough is written |
| [edges.cases.toml](edges.cases.toml) | edges | positive, 5 rows | empty, one zero byte, no UTF-8, Japanese, more than 64 KB |
| [misuse-a-list-for-bytes](misuse-a-list-for-bytes.kav) | misuse | negative | a list of numbers given for `Bytes` |
| [create-writer: misuse-text-to-write](../create-writer/misuse-text-to-write.kav) | misuse | negative | text given to `write` |
| [fails-after-finish](fails-after-finish.kav) | fails | failure | a write after `finish` is `Failed` with `finished` |
| [conformance: files-are-written-piece-by-piece](../../../conformance/14-standard-library/files-are-written-piece-by-piece.kav) | fails | failure | the same, printed whole |
| [recipes-copy-in-pieces](recipes-copy-in-pieces.kav) | recipes | positive | a copy written piece by piece, synced and renamed |
| [recipes-readings-with-a-header](recipes-readings-with-a-header.kav) | recipes | positive | a binary log: a tag, a count, then numbers |
| [stages-test-on-the-fake-disk](stages-test-on-the-fake-disk.kav) | stages | positive | under `kavach test` with `Fs = fake`, on the disk in memory |
