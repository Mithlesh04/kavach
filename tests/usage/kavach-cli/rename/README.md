# kavach-cli/rename

`kavach rename <Type>.<field> <new name>`: rename a field everywhere it is used, across the workspace, with the resolver rather than text replacement ([13.5](../../../../docs/spec/13-ai-tooling.md#135-edit-by-name-not-by-text-kavach-edit)). Not built yet, so every case is a known bug.

| Case | Category | Check | About |
|---|---|---|---|
| [basic-field](basic-field.kav) | basic | positive, known bug | kavach rename Order.amount total renames the field where it is declared and at every use: where an Order is made and where the field is read. |
| [inputs-other-module](inputs-other-module.kav) | inputs | positive, known bug | kavach rename finds a field's uses in every module, so the module that reads Order.amount is changed with the one that declares it. |
| [edges-same-name-kept](edges-same-name-kept.kav) | edges | positive, known bug | kavach rename uses the resolver, not text replacement, so a parameter that is also called amount keeps its name. |
| [misuse-unknown-option](misuse-unknown-option.kav) | misuse | failure | kavach rename takes a name and its new name; an option it doesn't take, --everywhere, prints its usage with exit code 2. Not marked as a known bug: today's unknown command ends with exit code 2 too. |
| n/a | misuse | | A rename to a name already taken: the spec says an edit that breaks the build writes nothing, but not whether `rename` is checked the same way |
| n/a | forms, fails, chain, mix, recipes | | not built (13.5), and 13.5 gives one form, `rename <Type>.<field> <new name>`, with no option and no failure but the misuse above |
| n/a | layout, types, nest, places | | a command line, not code: the shell splits its words, so it has no layout; it takes words, not typed values; it can't sit inside an expression; it runs from a shell, not from a place in code |
| n/a | stages | | `kavach rename` is no stage: a case with `Command:` runs it instead of the stages (format.md) |
