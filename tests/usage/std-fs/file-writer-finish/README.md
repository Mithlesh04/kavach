# std.fs.FileWriter.finish

`w.finish(sync: false) -> Int ! FsError` writes what a writer from `fs.create_writer` has gathered, closes the file, and gives how many bytes it holds. With `sync: true` it also forces them to the disk (`fsync`). After `finish`, `write` fails with `Failed(path, "finished")`, and `finish` gives the same count again ([spec 14.3, Writing a file piece by piece](../../../../docs/spec/14-standard-library/03-fs.md#writing-a-file-piece-by-piece)).

| Case | Category | Check | About |
|---|---|---|---|
| [basic-count-of-bytes](basic-count-of-bytes.kav) | basic | positive | the count of bytes from `write` and `write_text` |
| [forms.cases.toml](forms.cases.toml) | forms | positive, 4 rows | no argument, `sync` by name either way, `sync` by position |
| n/a | layout | | made by the tool from the other cases (format.md); no line break changes what the call means |
| [inputs.cases.toml](inputs.cases.toml) | inputs | positive, 3 rows | `sync` from a variable, a comparison, `not` |
| n/a | types | | it takes one `Bool` and gives an `Int`; it has no type parameter |
| [nest-in-a-template](nest-in-a-template.kav) | nest | positive | inside a template |
| [chain-then-max](chain-then-max.kav) | chain | positive | the count straight into `max` |
| [places-last-value-of-a-helper](places-last-value-of-a-helper.kav) | places | positive | the last value of a helper |
| [mix-match-on-the-count](mix-match-on-the-count.kav) | mix | positive | a `match` on the count, in a `for` loop |
| [edges-past-one-gathered-piece](edges-past-one-gathered-piece.kav) | edges | positive | one byte past 64 KB is written too |
| [create-writer: edges-finish-with-nothing-written](../create-writer/edges-finish-with-nothing-written.kav) | edges | positive | nothing written: 0 bytes |
| [create-writer: edges-finish-twice](../create-writer/edges-finish-twice.kav) | edges | positive | a second `finish` gives the same count |
| [misuse-sync-as-text](misuse-sync-as-text.kav) | misuse | negative | text given for `sync` |
| n/a | fails | | `finish` fails only when the system can't write, which a case can't cause on the host; a write after `finish` is in [file-writer-write](../file-writer-write/README.md) |
| [recipes-publish-only-a-whole-report](recipes-publish-only-a-whole-report.kav) | recipes | positive | renamed into place only when the count is the size planned |
| [stages-sync-on-the-fake-disk](stages-sync-on-the-fake-disk.kav) | stages | positive | under `kavach test` with `Fs = fake`, with `sync` |
