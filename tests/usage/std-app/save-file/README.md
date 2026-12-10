# std.app.save_file

`app.save_file(title, name, filters: [Filter] = []) -> String?` shows the system's save dialog, starting from the file name `name`, and gives where the person chose to save, or `none`. A `Filter(name:, extensions:)` lists a kind of file. It needs `Window`; writing the file still needs `Fs`. Under `kavach test` with the fake window, the person cancels. Spec [14.30](../../../../docs/spec/14-standard-library/30-app.md).

| Case | Category | Check | About |
|---|---|---|---|
| [basic-fake-person-cancels](basic-fake-person-cancels.kav) | basic | positive | `none`, with a name and a filter |
| [forms-named-arguments.cases.toml](../forms-named-arguments.cases.toml) | forms | positive, 1 row | arguments passed by name |
| [inputs-values-from-elsewhere.cases.toml](../inputs-values-from-elsewhere.cases.toml) | inputs | positive, 1 row | arguments from variables, expressions and calls |
| [types-each-type.cases.toml](../types-each-type.cases.toml) | types | positive, 1 row | the types it takes and gives, written out |
| [nest-inside-expressions.cases.toml](../nest-inside-expressions.cases.toml) | nest | positive, 1 row | inside another expression |
| [chain-results-feed-on.cases.toml](../chain-results-feed-on.cases.toml) | chain | positive, 1 row | its result feeds the next call |
| [places-where-it-may-appear.cases.toml](../places-where-it-may-appear.cases.toml) | places | positive, 1 row | in a function, a lambda, a loop, a `match` arm and a task |
| [mix-with-other-features.cases.toml](../mix-with-other-features.cases.toml) | mix | positive, 1 row | with files, dicts, records, optionals, `catch` and loops |
| [edges-limits.cases.toml](../edges-limits.cases.toml) | edges | positive, 1 row | Unicode and one-letter names, the ends of each limit, nothing scripted |
| [misuse-wrong-arguments-or-capability.cases.toml](../misuse-wrong-arguments-or-capability.cases.toml) | misuse | negative, 1 row | arguments of the wrong type or number, a missing capability, or a secret printed |
| [recipes-export-a-report](recipes-export-a-report.kav) | recipes | positive | a program exports a report where the person chooses, starting from a dated file name; a cancel exports nothing |
| n/a | layout | | made by the tool from the other cases (format.md): no line break changes what a call means |
| n/a | stages | | no contract on a value: every mistake is an error value (`AppError.Unavailable`) found only while running, so a value known while compiling and one worked out while running give the same |
| n/a | fails | | it can't fail: a cancel, or a machine with no screen, gives `none` |

Already in the conformance tests: dialogs need `Window`, a dialog may give `none`, filters ([tests/conformance/14-standard-library](../../../conformance/14-standard-library/README.md)).
