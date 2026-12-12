# kavach-cli/help

`kavach --help`, `kavach <command> --help` and `-h`, and a command `kavach` doesn't know ([10.5](../../../../docs/spec/10-modules-and-packages/05-command-line.md)). The usage text isn't fixed. The error for an unknown command is, and it goes to standard error with exit code 2.

| Case | Category | Check | About |
|---|---|---|---|
| [basic-all-commands](basic-all-commands.kav) | basic | positive | kavach --help prints the usage of every command, and ends with exit code 0. |
| [forms-each-command.cases.toml](forms-each-command.cases.toml) | forms | positive, 23 rows | `--help` for every command of 10.5, and `-h` for three |
| [misuse-unknown-command-alias](misuse-unknown-command-alias.kav) | misuse | failure | Through the kv alias, an unknown command, biuld, is the same error with exit code 2. |
| [misuse-unknown-command](misuse-unknown-command.kav) | misuse | failure | A command kavach doesn't know, chek, is an error that names the closest one, check, and ends with exit code 2. |
| [inputs.cases.toml](inputs.cases.toml) | inputs | positive, 6 rows | `-h` alone, `kv` with `--help`, a command of two words, `-h` for more commands |
| [edges-unknown-commands.cases.toml](edges-unknown-commands.cases.toml) | edges | failure, 3 rows | a command far from any, one letter, `--help` after a typo |
| n/a | fails | | asking for usage can't fail; an unknown command is a mistake in the command line, under `misuse` and `edges` |
| n/a | chain, mix, recipes | | the usage text has no fixed form, so no later command reads it and no recipe can use it |
| n/a | layout, types, nest, places | | a command line, not code: the shell splits its words, so it has no layout; it takes words, not typed values; it can't sit inside an expression; it runs from a shell, not from a place in code |
| n/a | stages | | `--help` is no stage: a case with `Command:` runs it instead of the stages (format.md) |
