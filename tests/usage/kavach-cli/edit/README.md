# kavach-cli/edit

`kavach edit`: change code by the name of what changes, not by its text: `kavach edit replace <module>.<name>` puts in the declaration it reads from standard input, and `kavach edit add-field <Type> "<field>"` adds a field. An edit is checked before it is saved; if it breaks the build, nothing is written and the errors come back ([13.5](../../../../docs/spec/13-ai-tooling/05-edit-by-name.md)). Any other part is changed by its place, lines by their mark ([13.13](../../../../docs/spec/13-ai-tooling/13-places.md)). The cases give the new declaration with `Stdin:`, as the spec's `< new_fn.kav` does.

| Case | Category | Check | About |
|---|---|---|---|
| [basic-replace-function](basic-replace-function.kav) | basic | positive | kavach edit replace puts the new function it reads from standard input in place of the one it names, and leaves the rest of the file as it was. |
| [basic-add-param](basic-add-param.kav) | basic | positive | kavach edit add-param gives a function one more parameter and every call its value, so the program still runs. |
| [misuse-add-field-breaks-build](misuse-add-field-breaks-build.kav) | misuse | failure | A field added with no default breaks the code that makes an Order, so kavach edit add-field writes nothing and ends with exit code 1. |
| [edges-after-a-declaration](edges-after-a-declaration.kav) | edges | positive | kavach edit after orders.fee puts a new constant on the line after that one. |
| [forms-lines](forms-lines.kav) | forms | positive | kavach edit replace changes lines by their number, with the mark kavach read gave. |
| [forms-several-changes](forms-several-changes.kav) | forms | positive | kavach edit - takes several changes from standard input, each after a line with >>>, and saves them together. |
| [forms-some-of-the-lines-read](forms-some-of-the-lines-read.kav) | forms | positive | After the mark of what was read, /16 names one of its lines, so that line is changed with no second read. |
| [misuse-input-cut-off](misuse-input-cut-off.kav) | misuse | failure | kavach edit - saves nothing when its input has no >>> end: it may be cut off. Exit code 1. |
| [misuse-lines-that-changed](misuse-lines-that-changed.kav) | misuse | failure | A mark that isn't the lines' own means they changed since they were read: nothing is written, with exit code 1. |
| n/a | inputs, fails, chain, mix, recipes | | every declaration of the repository is changed by `tools/ai/tests/edit.rs` |
| n/a | layout, types, nest, places | | a command line, not code: the shell splits its words, so it has no layout; it takes words, not typed values; it can't sit inside an expression; it runs from a shell, not from a place in code |
| n/a | stages | | `kavach edit` is no stage: a case with `Command:` runs it instead of the stages (format.md) |
