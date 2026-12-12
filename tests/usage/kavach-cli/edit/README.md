# kavach-cli/edit

`kavach edit`: change code by the name of what changes, not by its text: `kavach edit replace <module>.<name>` puts in the declaration it reads from standard input, and `kavach edit add-field <Type> "<field>"` adds a field. An edit is checked before it is saved; if it breaks the build, nothing is written and the errors come back ([13.5](../../../../docs/spec/13-ai-tooling.md#135-edit-by-name-not-by-text-kavach-edit)). Not built yet, so every case is a known bug. The cases give the new declaration with `Stdin:`, as the spec's `< new_fn.kav` does.

| Case | Category | Check | About |
|---|---|---|---|
| [basic-replace-function](basic-replace-function.kav) | basic | positive, known bug | kavach edit replace puts the new function it reads from standard input in place of the one it names, and leaves the rest of the file as it was. |
| [misuse-add-field-breaks-build](misuse-add-field-breaks-build.kav) | misuse | failure, known bug | A field added with no default breaks the code that makes an Order, so kavach edit add-field writes nothing and ends with exit code 1. |
| n/a | forms | | `add-field` that saves: the spec doesn't say where in the type the new field goes |
| n/a | inputs, edges, fails, chain, mix, recipes | | not built (13.5), and 13.5 gives only one use each of `replace` and `add-field`, both here; what other declarations, empty input or a name that doesn't exist give isn't said |
| n/a | layout, types, nest, places | | a command line, not code: the shell splits its words, so it has no layout; it takes words, not typed values; it can't sit inside an expression; it runs from a shell, not from a place in code |
| n/a | stages | | `kavach edit` is no stage: a case with `Command:` runs it instead of the stages (format.md) |
