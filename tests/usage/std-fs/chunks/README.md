# std.fs.chunks

`fs.chunks(path, size) -> Stream<Bytes> ! FsError` gives a file's bytes in pieces of `size`, the last maybe shorter, as a `for` loop goes. The stream has a list's reading methods ([2.22](../../../../docs/spec/02-types/22-streams.md)). It needs `Fs.read` ([spec 14.3](../../../../docs/spec/14-standard-library/03-fs.md)). Streams are not built yet (2.22): the cases that use a stream's methods or the `Stream` type say `Known-bug: not built (spec 2.22)`.

| Case | Category | Check | About |
|---|---|---|---|
| [basic-pieces-of-a-file](basic-pieces-of-a-file.kav) | basic | positive | pieces of 4, the last shorter |
| [inputs.cases.toml](inputs.cases.toml) | inputs | positive, 4 rows | the size as a literal, a variable, an expression and a call's result |
| [nest-stream-as-an-argument](nest-stream-as-an-argument.kav) | nest | positive | the stream passed straight into a function |
| [chain-count-full-pieces](chain-count-full-pieces.kav) | chain | positive | `count` straight after `fs.chunks` |
| [edges.cases.toml](edges.cases.toml) | edges | positive, 4 rows | size 1, a size that leaves one byte, the file's size, larger than the file |
| [misuse-text-size](misuse-text-size.kav) | misuse | negative | the size given as text |
| [conformance: files-are-read-as-the-loop-goes](../../../conformance/14-standard-library/files-are-read-as-the-loop-goes.kav) | fails | failure | a missing file is `NotFound` |
| [conformance: big-chunks-read-the-whole-file-in-order](../../../conformance/14-standard-library/big-chunks-read-the-whole-file-in-order.kav) | edges | positive | pieces of 1 MB or more, in order |
| n/a | edges | | a size of 0 or below: the spec doesn't say what it does (open question) |
| [recipes-copy-a-file-piece-by-piece](recipes-copy-a-file-piece-by-piece.kav) | recipes | positive | a file copied into a writer piece by piece |
| [stages-wrong-half.cases.toml](../stages-wrong-half.cases.toml), row `std.fs.chunks` | stages | negative | a function that lists only `Fs.write` is refused at check |
| [stages-fake-disk-in-a-test](stages-fake-disk-in-a-test.kav) | stages | positive | Under kavach test with Fs = fake, fs.chunks reads in pieces a file the test wrote to the disk in memory; the last piece is shorter. |
| n/a | stages (folder) | | the folder check is `read_text`'s (8.1); a stream kept in a variable to catch its error is not built yet (14.3) |
