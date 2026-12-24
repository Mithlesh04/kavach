# std.cli.parse

`cli.parse<T>() -> T ! CliError` parses the program's arguments into a record type `T`, one option per field (`max_count` is `--max-count`), or into a union type `T` whose variants are commands. A field without a default and not optional is required; `--help` gives the usage as the error. It needs `Env`. See [spec 14.6](../../../../docs/spec/14-standard-library/06-io-and-cli.md).

| Case | Category | Check | About |
|---|---|---|---|
| [basic-options-into-a-record](basic-options-into-a-record.kav) | basic | positive | options into a record, defaults kept |
| [conformance: cli-parse-reads-a-command](../../../conformance/14-standard-library/cli-parse-reads-a-command.kav) | forms | positive | a union of commands |
| [conformance: cli-parse-a-command-without-fields-takes-no-options](../../../conformance/14-standard-library/cli-parse-a-command-without-fields-takes-no-options.kav) | forms | positive | a command without fields |
| n/a | layout | | made by the tool from the other cases (format.md); no line break changes what the call means |
| [inputs-an-optional-number-given](inputs-an-optional-number-given.kav) | inputs | positive | optional fields, given and left out |
| [conformance: cli-parse-reads-every-field-kind](../../../conformance/14-standard-library/cli-parse-reads-every-field-kind.kav) | inputs | positive | every kind of field |
| [types.cases.toml](types.cases.toml) | types | positive, 8 rows | a field of each type the spec allows: `String`, numbers, `Bool`, optionals |
| [nest-double-the-limit](nest-double-the-limit.kav) | nest | positive | inside an expression |
| [chain-upper-the-name](chain-upper-the-name.kav) | chain | positive | a field, then upper |
| [places-in-a-helper](places-in-a-helper.kav) | places | positive | inside a helper function main calls, its error caught there |
| [places-a-project-names-the-program](places-a-project-names-the-program.kav) | places | positive | in a project, the usage names the program by its package |
| [mix-with-if-let](mix-with-if-let.kav) | mix | positive | an optional option read with `if let` |
| [mix-a-checked-value-fails](mix-a-checked-value-fails.kav) | mix | failure | a helper fails with `Error` on a value out of range; `main` prints it and exits with 2 |
| [mix-a-method-with-a-named-default](mix-a-method-with-a-named-default.kav) | mix | positive | a method of the options record, its default argument left out and given by name |
| [mix-commands-in-a-match-with-a-guard.cases.toml](mix-commands-in-a-match-with-a-guard.cases.toml) | mix | positive, 6 rows | commands matched with a guard, a default and an optional |
| [mix-defaults-and-optionals.cases.toml](mix-defaults-and-optionals.cases.toml) | mix | positive, 11 rows | options in `if`, `match` with a guard, `??`, `?.`, lambdas, a list, a tuple, a dict and a whole-record print |
| [mix-count-as-a-range-end](mix-count-as-a-range-end.kav) | mix | positive | a number option ends a `for` loop's range |
| [edges-unicode-value](edges-unicode-value.kav) | edges | positive | a value past ASCII |
| [edges-largest-int-value](edges-largest-int-value.kav) | edges | positive | the largest `Int` |
| [misuse-parse-without-try](misuse-parse-without-try.kav) | misuse | negative | its error not handled |
| [conformance: cli-parse-fields-are-plain-values](../../../conformance/14-standard-library/cli-parse-fields-are-plain-values.kav) | misuse | negative | a list field |
| [conformance: cli-parse-needs-env](../../../conformance/14-standard-library/cli-parse-needs-env.kav) | misuse | negative | a `pub fn` without `uses Env` |
| [fails-past-a-uint8](fails-past-a-uint8.kav) | fails | failure | 300 for a `UInt8` field |
| [conformance: cli-parse-refuses-a-bad-value](../../../conformance/14-standard-library/cli-parse-refuses-a-bad-value.kav) | fails | failure | a value of the wrong type |
| [conformance: cli-parse-reports-missing-options](../../../conformance/14-standard-library/cli-parse-reports-missing-options.kav) | fails | failure | a required option missing |
| [conformance: cli-parse-refuses-an-unknown-option](../../../conformance/14-standard-library/cli-parse-refuses-an-unknown-option.kav) | fails | failure | an unknown option |
| [recipes-backup-options](recipes-backup-options.kav) | recipes | positive | a backup tool's options, a flag among them |
| [recipes-resize-command](recipes-resize-command.kav) | recipes | positive | two commands; resize keeps the shape when the height is left out |
| [recipes-report-options-with-an-optional](recipes-report-options-with-an-optional.kav) | recipes | positive | an option joined with `=`, and an optional one left out |
| [stages-test-needs-env.cases.toml](../stages-test-needs-env.cases.toml), row `std.cli.parse` | stages | negative | `main` has every capability; a `test` block without `uses Env` is refused at check |
