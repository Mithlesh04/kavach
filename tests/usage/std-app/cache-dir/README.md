# std.app.cache_dir

`app.cache_dir(name) -> String ! AppError` gives the folder where the program called `name` keeps what it can make again, which the system may clear, made with its parents if missing: `%LOCALAPPDATA%\name\cache` on Windows, `$XDG_CACHE_HOME/name` or `~/.cache/name` on Linux, `~/Library/Caches/name` on macOS. It needs `Fs.write`. Spec [14.30](../../../../docs/spec/14-standard-library/30-app.md).

| Case | Category | Check | About |
|---|---|---|---|
| [basic-follows-xdg-cache-home](basic-follows-xdg-cache-home.kav) | basic | positive | the folder under `XDG_CACHE_HOME`, and it exists |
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
| [recipes-a-thumbnail-cache-path](recipes-a-thumbnail-cache-path.kav) | recipes | positive | a photo viewer keeps thumbnails it can make again in its cache folder, one file a photo |
| n/a | layout | | made by the tool from the other cases (format.md): no line break changes what a call means |
| n/a | stages | | no contract on a value: every mistake is an error value (`AppError.Unavailable`) found only while running, so a value known while compiling and one worked out while running give the same |

Already in the conformance tests: the fake folders under test, `Fs.write` needed for folders ([tests/conformance/14-standard-library](../../../conformance/14-standard-library/README.md)).
