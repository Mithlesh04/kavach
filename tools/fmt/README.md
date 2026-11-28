# tools/fmt (`kavach-fmt`)

The formatter behind `kavach fmt` (spec [12.7](../../docs/spec/12-maintainability.md#127-one-way-to-write-it)): one style, no options. It changes only the layout of lines (indentation, trailing spaces, blank lines, line endings), never what is on them, so comments stay where they are, and never a name: a name in the wrong style (spec 1.5) is renamed by `kavach fix` (`tools/lsp/src/names.rs`). After the layout pass, the file's tokens must be the same as before; otherwise nothing is written.

| File | Job |
|---|---|
| `src/lib.rs` | `format`: indentation from open delimiters, continued lines, comments, blank lines |
| `src/tests.rs` | Table tests, a second run changes nothing, and every `.kav` file in the repository is formatted |
