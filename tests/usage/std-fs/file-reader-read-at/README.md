# std.fs.FileReader.read_at

`f.read_at(offset, n, from_end: false) -> Bytes ! FsError` reads at most `n` bytes from byte `offset` of a file opened with `fs.open`. A read is the slice `contents[offset:offset + n]` of the file as it is now, clamped as a slice is (2.19): past the end it gives fewer bytes or none, never an error. With `from_end: true`, `offset` counts back from the end. It needs `Fs.read` ([spec 14.3, Reading at any offset](../../../../docs/spec/14-standard-library/03-fs.md#reading-at-any-offset)).

| Case | Category | Check | About |
|---|---|---|---|
| [basic-four-bytes-from-the-middle](basic-four-bytes-from-the-middle.kav) | basic | positive | 4 bytes from byte 5 |
| [forms.cases.toml](forms.cases.toml) | forms | positive, 6 rows | by position, by name, `from_end` written out, by name and by position |
| n/a | layout | | made by the tool from the other cases (format.md); no line break changes what the call means |
| [inputs.cases.toml](inputs.cases.toml) | inputs | positive, 3 rows | an offset from `size()`, a length from a call, `from_end` from a variable |
| [open: inputs.cases.toml](../open/inputs.cases.toml) | inputs | positive, 5 rows | a literal, a variable, an expression, from the end, past the end |
| n/a | types | | it takes two `Int`s and a `Bool` and gives `Bytes`; it has no type parameter |
| [nest-in-a-comparison](nest-in-a-comparison.kav) | nest | positive | inside `==` in an `if` condition |
| [chain-read-a-number](chain-read-a-number.kav) | chain | positive | the bytes straight into `read<UInt32>` |
| [places-shared-by-two-tasks](places-shared-by-two-tasks.kav) | places | positive | one reader shared by two spawned tasks |
| [mix-for-with-match-on-the-length](mix-for-with-match-on-the-length.kav) | mix | positive | a `for` loop of offsets and a `match` on the length |
| [edges.cases.toml](edges.cases.toml) | edges | positive, 6 rows | n of 0, the last byte, at the end, the whole file, `from_end` at 0 and past the start |
| [conformance: fs-read-at-reads-any-part](../../../conformance/14-standard-library/fs-read-at-reads-any-part.kav) | edges | positive | reads in any order, a negative `n` |
| [conformance: fs-read-at-sees-a-shorter-file](../../../conformance/14-standard-library/fs-read-at-sees-a-shorter-file.kav) | edges | positive | a file made shorter gives fewer bytes |
| [misuse-length-left-out](misuse-length-left-out.kav) | misuse | negative | `n` left out |
| [open: misuse-text-offset](../open/misuse-text-offset.kav) | misuse | negative | an offset given as text |
| n/a | fails | | a read fails only when the system can't read, which a case can't cause on the host; a short file gives fewer bytes, never an error |
| [recipes-is-the-download-complete](recipes-is-the-download-complete.kav) | recipes | positive | the last 5 bytes tell a whole PDF from one cut short |
| [conformance: fs-read-at-and-map-use-the-fake-disk-under-test](../../../conformance/14-standard-library/fs-read-at-and-map-use-the-fake-disk-under-test.kav) | stages | positive | under `kavach test` with `Fs = fake`, the reads come from the disk in memory |
