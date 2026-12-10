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
| [recipes-a-local-env-file](recipes-a-local-env-file.kav) | recipes | positive | `.env.local` named by `[env] file` |
| [recipes-a-start-up-summary](recipes-a-start-up-summary.kav) | recipes | positive | shell beats `[env.vars]` beats `.env` |
| [fails-wrong-line](fails-wrong-line.kav) | fails | failure | a wrong line in `.env` ends the program at its first `env` call, exit code 2 |
| [forms.cases.toml](forms.cases.toml) | forms | positive, 6 rows | `[env] file` under a header, as a dotted key, an inline table, a literal string, a quoted key |
| [inputs.cases.toml](inputs.cases.toml) | inputs | positive, 5 rows | `file` beside `kavach.toml`, with `./`, in folders, with no leading dot |
| [inputs-texts-converted](inputs-texts-converted.kav) | inputs | positive | 10.13's example: `"8080"`, `"true"` and `"a,b,c"` converted to a number, a boolean and a list |
| [nest.cases.toml](nest.cases.toml) | nest | positive, 5 rows | `[env.vars]` as a table, an inline table, dotted keys, beside `[env] file` |
| [places.cases.toml](places.cases.toml) | places | positive, 3 rows | `[env]` in a workspace root, a member, or both: each package's own |
| [edges.cases.toml](edges.cases.toml) | edges | positive, 11 rows | an empty `.env`, only comments, empty values, a name twice, spaces, `#`, Unicode, a long value |
| n/a | types | | every TOML type `[env.vars]` takes is [basic-vars-values](basic-vars-values.cases.toml), and a list or a table is [misuse-vars-list-or-table](misuse-vars-list-or-table.cases.toml); `file` takes text only (10.11) |
| n/a | chain | | a setting gives no value that feeds a next call; which value wins is [mix-which-value-wins](mix-which-value-wins.cases.toml) |
| n/a | layout | | TOML's own layout (spaces, comments, blank lines) is read by the TOML reader; the tool's layout variants rewrite Kavach code only |
| n/a | stages | | run reads the file as the program starts, a built program the copy beside it, with the same winner ([mix-shell-wins](mix-shell-wins.cases.toml) runs at every stage); `KAVACH_ENV_FILE` is in [env/](../env/README.md) |
