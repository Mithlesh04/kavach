# kavach-toml/dot-env

`[env]` in `kavach.toml` (`file` and `vars`) and the `.env` file it names ([10.13](../../../../docs/spec/10-modules-and-packages/13-environment-variables.md)). The folder is named `dot-env` because [env/](../env/README.md) holds the environment variables. Which value wins, strongest first: the real environment, `[env.vars]`, the file. The conformance tests cover a variable that isn't set and a value being secret.

| Case | Category | Check | About |
|---|---|---|---|
| [basic-dot-env-beside-toml](basic-dot-env-beside-toml.kav) | basic | positive | `.env` beside `kavach.toml` is read |
| [basic-file-key](basic-file-key.kav) | basic | positive | `[env] file` names another file |
| [basic-dot-env-lines.cases.toml](basic-dot-env-lines.cases.toml) | basic | positive, 10 rows | every form of a `.env` line |
| [basic-dot-env-newline](basic-dot-env-newline.kav) | basic | positive | `\n` in double quotes |
| [basic-vars-values.cases.toml](basic-vars-values.cases.toml) | basic | positive, 9 rows | each kind of `[env.vars]` value, as text |
| [misuse-vars-list-or-table.cases.toml](misuse-vars-list-or-table.cases.toml) | misuse | negative, 4 rows | a list or a table in `[env.vars]` |
| [mix-which-value-wins.cases.toml](mix-which-value-wins.cases.toml) | mix | positive, 6 rows | `[env.vars]` beats the file |
| [mix-shell-wins.cases.toml](mix-shell-wins.cases.toml) | mix | positive, 4 rows | the real environment beats both |
| [mix-dependency-dot-env-not-read](mix-dependency-dot-env-not-read.kav) | mix | positive | a dependency's `.env` isn't read |
| [misuse-unknown-key.cases.toml](misuse-unknown-key.cases.toml) | misuse | negative, 3 rows | keys `[env]` doesn't have |
| [mix.matrix.toml](mix.matrix.toml) | mix | positive | the file, `[env.vars]` and the real environment together |
| [recipes-port-from-env](recipes-port-from-env.kav) | recipes | positive | a server reads its port, hosts and debug switch, and converts them |
| [fails-wrong-line](fails-wrong-line.kav) | fails | failure | a wrong line in `.env` ends the program at its first `env` call, exit code 2 |
| n/a | stages | | run reads the file as the program starts, a built program the copy beside it, with the same winner ([mix-shell-wins](mix-shell-wins.cases.toml) runs at every stage); `KAVACH_ENV_FILE` is in [env/](../env/README.md) |
