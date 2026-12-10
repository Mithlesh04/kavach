# std.app.data_dir

`app.data_dir(name) -> String ! AppError` gives the folder where the program called `name` keeps its data, made with its parents if missing: `%APPDATA%\name` on Windows, `$XDG_DATA_HOME/name` or `~/.local/share/name` on Linux, `~/Library/Application Support/name` on macOS. It needs `Fs.write`. Spec [14.30](../../../../docs/spec/14-standard-library/30-app.md).

| Case | Category | Check | About |
|---|---|---|---|
| [basic-follows-xdg-data-home](basic-follows-xdg-data-home.kav) | basic | positive | the folder under `XDG_DATA_HOME`, and it exists |
| [misuse-needs-fs-write](misuse-needs-fs-write.kav) | misuse | negative | a function with only `Fs.read` |
| [forms-named-arguments.cases.toml](../forms-named-arguments.cases.toml) | forms | positive, 1 row | arguments passed by name |
| [inputs-values-from-elsewhere.cases.toml](../inputs-values-from-elsewhere.cases.toml) | inputs | positive, 1 row | arguments from variables, expressions and calls |
| [types-each-type.cases.toml](../types-each-type.cases.toml) | types | positive, 1 row | the types it takes and gives, written out |
| [nest-inside-expressions.cases.toml](../nest-inside-expressions.cases.toml) | nest | positive, 1 row | inside another expression |
| [chain-results-feed-on.cases.toml](../chain-results-feed-on.cases.toml) | chain | positive, 1 row | its result feeds the next call |
| [places-where-it-may-appear.cases.toml](../places-where-it-may-appear.cases.toml) | places | positive, 1 row | in a function, a lambda, a loop, a `match` arm and a task |
| [mix-with-other-features.cases.toml](../mix-with-other-features.cases.toml) | mix | positive, 1 row | with files, dicts, records, optionals, `catch` and loops |
| [edges-limits.cases.toml](../edges-limits.cases.toml) | edges | positive, 1 row | Unicode and one-letter names, the ends of each limit, nothing scripted |
| [misuse-wrong-arguments-or-capability.cases.toml](../misuse-wrong-arguments-or-capability.cases.toml) | misuse | negative, 1 row | arguments of the wrong type or number, a missing capability, or a secret printed |
| [fails-unavailable-in-a-test.cases.toml](../fails-unavailable-in-a-test.cases.toml) | fails | failure, 1 row | `Unavailable` from a value 14.30 refuses: the test fails |
| [recipes-save-the-game](recipes-save-the-game.kav) | recipes | positive | a game writes its save into its own data folder and reads it back next time; the test runs on the in-memory file system |
| n/a | layout | | made by the tool from the other cases (format.md): no line break changes what a call means |
| n/a | stages | | no contract on a value: every mistake is an error value (`AppError.Unavailable`) found only while running, so a value known while compiling and one worked out while running give the same |

Already in the conformance tests: the fake folders under test, `Fs.write` needed for folders and crash reports ([tests/conformance/14-standard-library](../../../conformance/14-standard-library/README.md)).
