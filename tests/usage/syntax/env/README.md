# env

`env(name)` reads an environment variable. It needs `Env`, fails when the variable is not set, and gives a secret `String`, shown only through `reveal`. A `.env` file beside `kavach.toml` (or the one `[env] file` names) and `[env.vars]` give variables too; the real environment wins over `[env.vars]`, which wins over the file. Spec [10.13](../../../../docs/spec/10-modules-and-packages/13-environment-variables.md).

| Case | Category | Check | About |
|---|---|---|---|
| [basic-read-a-variable](basic-read-a-variable.kav) | basic | positive | a variable set for the run, revealed |
| [inputs-name-in-a-constant](inputs-name-in-a-constant.kav) | inputs | positive | the name held in a constant |
| [inputs-dot-env-file](inputs-dot-env-file.kav) | inputs | positive | two variables from `.env`, with a comment and a blank line |
| [inputs-vars-in-kavach-toml.cases.toml](inputs-vars-in-kavach-toml.cases.toml) | inputs | positive, 5 rows | `[env.vars]` text, whole number, float and booleans, each read as text |
| [inputs-three-conversions](inputs-three-conversions.kav) | inputs | positive | `PORT` to an `Int`, `DEBUG` to a `Bool` with a default, `HOSTS` split into a list |
| [forms-dot-env-lines.cases.toml](forms-dot-env-lines.cases.toml) | forms | positive, 8 rows | each way to write a `.env` line: `export`, quotes, escapes, `$HOME`, Unicode |
| [nest-converted-to-int](nest-converted-to-int.kav) | nest | positive | inside `reveal` and `Int` |
| [chain-split-into-a-list](chain-split-into-a-list.kav) | chain | positive | revealed, then split |
| [edges-default-for-a-bool](edges-default-for-a-bool.kav) | edges | positive | not set: a default with `catch`, made a `Bool` |
| [places.cases.toml](places.cases.toml) | places | positive, 7 rows | a function and a method with `uses Env`, a for loop, an if, a match arm, a block's value, a template |
| [mix-vars-beat-the-file](mix-vars-beat-the-file.kav) | mix | positive | `[env.vars]` wins over `.env` |
| [mix-environment-beats-vars](mix-environment-beats-vars.kav) | mix | positive | the real environment wins over both |
| [mix-file-named-in-kavach-toml](mix-file-named-in-kavach-toml.kav) | mix | positive | `[env] file` is read instead of `.env` |
| [misuse-without-try](misuse-without-try.kav) | misuse | negative | the error not handled |
| [misuse-without-uses-env](misuse-without-uses-env.kav) | misuse | negative | no `uses Env` |
| [misuse-secret-in-a-template](misuse-secret-in-a-template.kav) | misuse | negative | a template built from the secret, printed |
| [misuse-text-used-as-a-number](misuse-text-used-as-a-number.kav) | misuse | negative | the text given where an `Int` goes |
| [fails-variable-not-set](fails-variable-not-set.kav) | fails | failure | not set, passed on with `try`: exit code 1 |
| [recipes-server-settings-with-defaults](recipes-server-settings-with-defaults.kav) | recipes | positive | port and debug flag, each with a default |
| [stages-secret-printed-in-a-function-never-called](stages-secret-printed-in-a-function-never-called.kav) | stages | negative | the secret printed in a function never called |
| n/a | layout | | made by the tool from the cases above; no line break changes a call's meaning (1.1) |
| n/a | types | | `env` always gives a secret `String` (10.13); other types come from converting it once revealed, as [nest-converted-to-int](nest-converted-to-int.kav) and [edges-default-for-a-bool](edges-default-for-a-bool.kav) show |

A wrong line in a `.env` file is in [kavach-toml/dot-env](../../kavach-toml/dot-env/fails-wrong-line.kav). Not written: `--env`, `--env-file` and `kavach build --env`, which a case can't pass. That `kavach run` ignores `KAVACH_ENV_FILE` is in [kavach-toml/env](../../kavach-toml/env/stages-run-ignores-kavach-env-file.kav). Conformance tests already cover: [env-values-are-secret](../../../conformance/10-modules/env-values-are-secret.kav), [env-fails-when-a-variable-is-not-set](../../../conformance/10-modules/env-fails-when-a-variable-is-not-set.kav).
