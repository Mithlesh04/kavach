# kavach-cli/outline

`kavach outline <file or module>`: a module without function bodies ([13.3](../../../../docs/spec/13-ai-tooling/README.md)). Its output's form is an open question of chapter 13, so cases check the exit code.

| Case | Category | Check | About |
|---|---|---|---|
| [basic.cases.toml](basic.cases.toml) | basic | positive, 3 rows | a file, a module name, and `kv outline` |
| [inputs-one-file](inputs-one-file.kav) | inputs | positive | kavach outline takes a file in no project, with its types, signatures, contracts, examples and doc comments. |
| [misuse-unknown-option](misuse-unknown-option.kav) | misuse | failure | kavach outline always leaves out function bodies and has no --no-bodies, so it prints its usage with exit code 2. |
| [edges-types-only](edges-types-only.kav) | edges | positive | A module with types and no function has no body to leave out; kavach outline prints it all and ends with exit code 0. |
| n/a | forms | | a file, a module name and `kv outline` are its forms, all in basic |
| n/a | fails | | outline reads declarations only, so correct code can't make it fail; a file that doesn't exist is a mistake in the command line, and a module with errors has no exit code in the spec |
| n/a | chain, mix, recipes | | its output's form is an open question of chapter 13, so no later command or recipe can read it; it uses no index (13.9) and no setting |
| n/a | layout, types, nest, places | | a command line, not code: the shell splits its words, so it has no layout; it takes words, not typed values; it can't sit inside an expression; it runs from a shell, not from a place in code |
| n/a | stages | | `kavach outline` is no stage: a case with `Command:` runs it instead of the stages (format.md) |
