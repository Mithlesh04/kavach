# kavach-cli/help

`kavach --help`, `kavach <command> --help` and `-h`, and a command `kavach` doesn't know ([10.5](../../../../docs/spec/10-modules-and-packages/05-command-line.md)). The usage text isn't fixed. The error for an unknown command is, but the spec doesn't say whether it goes to standard output or standard error, so cases check exit code 2 only.

| Case | Category | Check | About |
|---|---|---|---|
| [basic-all-commands](basic-all-commands.kav) | basic | positive | kavach --help prints the usage of every command, and ends with exit code 0. |
| [forms-each-command.cases.toml](forms-each-command.cases.toml) | forms | positive, 23 rows | `--help` for every command of 10.5, and `-h` for three |
| [misuse-unknown-command-alias](misuse-unknown-command-alias.kav) | misuse | failure | Through the kv alias, an unknown command, biuld, is the same error with exit code 2. |
| [misuse-unknown-command](misuse-unknown-command.kav) | misuse | failure | A command kavach doesn't know, chek, is an error that names the closest one, check, and ends with exit code 2. |
