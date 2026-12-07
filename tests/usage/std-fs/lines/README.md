# std.fs.lines

`fs.lines(path) -> Stream<String> ! FsError` gives a file's lines as a `for` loop goes, without their line ending (`\n` or `\r\n`). The stream has a list's reading methods ([2.22](../../../../docs/spec/02-types/22-streams.md)). It needs `Fs.read` ([spec 14.3](../../../../docs/spec/14-standard-library/03-fs.md)). Streams are not built yet (2.22): the cases that use a stream's methods or the `Stream` type say `Known-bug: not built (spec 2.22)`.

| Case | Category | Check | About |
|---|---|---|---|
| [basic-count-error-lines](basic-count-error-lines.kav) | basic | positive | lines holding `ERROR` counted |
| [forms-catch-in-the-loop-header](forms-catch-in-the-loop-header.kav) | forms | failure | `catch` in the loop's header takes the error opening the file |
| [nest-stream-as-an-argument](nest-stream-as-an-argument.kav) | nest | positive | the stream passed straight into a function |
| [chain-count-matching-lines](chain-count-matching-lines.kav) | chain | positive | `count` straight after `fs.lines` |
| [edges-unicode-and-blank-lines](edges-unicode-and-blank-lines.kav) | edges | positive | Unicode and a blank line |
| [misuse-loop-without-try](misuse-loop-without-try.kav) | misuse | negative | the error must be handled in the header |
| [misuse-pub-fn-without-fs-read](misuse-pub-fn-without-fs-read.kav) | misuse | negative | a `pub fn` must list `Fs.read` |
| [conformance: files-are-read-as-the-loop-goes](../../../conformance/14-standard-library/files-are-read-as-the-loop-goes.kav) | edges | positive | `\r\n` endings, an empty line, a last line without an ending |
| [conformance: read-errors-go-to-the-loop-header](../../../conformance/14-standard-library/read-errors-go-to-the-loop-header.kav) | fails | failure | a line that isn't UTF-8 goes to the header's `try` or `catch` |
| [recipes-show-warnings-with-line-numbers](recipes-show-warnings-with-line-numbers.kav) | recipes | positive | warnings shown with their line numbers |
| [stages-wrong-half.cases.toml](../stages-wrong-half.cases.toml), row `std.fs.lines` | stages | negative | a function that lists only `Fs.write` is refused at check |
| [stages-fake-disk-in-a-test](stages-fake-disk-in-a-test.kav) | stages | positive | Under kavach test with Fs = fake, fs.lines reads, line by line, a log the test wrote to the disk in memory. |
| n/a | stages (folder) | | the folder check is `read_text`'s (8.1); a stream kept in a variable to catch its error is not built yet (14.3) |
