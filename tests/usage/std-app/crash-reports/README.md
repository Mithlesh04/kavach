# std.app.crash_reports

`app.crash_reports(folder) ! AppError` makes the folder, and from then on a panic that ends the program also writes a report into it: a file `crash-<time>.txt` with the message, where it happened, the functions that were running, the program, Kavach's version, the system and the time. It needs `Fs.write`. Spec [14.30](../../../../docs/spec/14-standard-library/30-app.md).

| Case | Category | Check | About |
|---|---|---|---|
| [basic-makes-the-folder](basic-makes-the-folder.kav) | basic | positive | the folder is made, and no report without a panic |
| [conformance: app-a-crash-report-names-the-program](../../../conformance/14-standard-library/app-a-crash-report-names-the-program.kav) | basic | conformance | a report after a panic: already a conformance test, linked, not copied |
| [conformance: app-crash-reports-need-fs-write](../../../conformance/14-standard-library/app-crash-reports-need-fs-write.kav) | misuse | negative | already a conformance test, linked, not copied |
| [forms-named-arguments.cases.toml](../forms-named-arguments.cases.toml) | forms | positive, 1 row | arguments passed by name |
| [inputs-values-from-elsewhere.cases.toml](../inputs-values-from-elsewhere.cases.toml) | inputs | positive, 1 row | arguments from variables, expressions and calls |
| [types-each-type.cases.toml](../types-each-type.cases.toml) | types | positive, 1 row | the types it takes and gives, written out |
| [places-where-it-may-appear.cases.toml](../places-where-it-may-appear.cases.toml) | places | positive, 1 row | in a function, a lambda, a loop, a `match` arm and a task |
| [mix-with-other-features.cases.toml](../mix-with-other-features.cases.toml) | mix | positive, 1 row | with files, dicts, records, optionals, `catch` and loops |
| [misuse-wrong-arguments-or-capability.cases.toml](../misuse-wrong-arguments-or-capability.cases.toml) | misuse | negative, 1 row | arguments of the wrong type or number, a missing capability, or a secret printed |
| [recipes-reports-beside-the-saves](recipes-reports-beside-the-saves.kav) | recipes | positive | a game sends its crash reports to a folder beside its saves, first thing at start; under the fake file system nothing is written |
| n/a | layout | | made by the tool from the other cases (format.md): no line break changes what a call means |
| n/a | stages | | no contract on a value: every mistake is an error value (`AppError.Unavailable`) found only while running, so a value known while compiling and one worked out while running give the same |
| n/a | nest, chain | | it gives nothing, so it is neither inside an expression nor has a result to chain from |
| n/a | fails | | under the fake file system it makes no folder and writes nothing, so it can't fail there, and no case makes a folder on the host |
| n/a | edges | | under the fake file system it writes nothing, so no edge value changes what a case can see |
