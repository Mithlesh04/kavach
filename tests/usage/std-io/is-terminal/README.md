# std.io.is_terminal

`io.is_terminal() -> Bool` says whether standard output is a terminal: `false` for a file, a pipe or a test. It needs `Console`. See [spec 14.6](../../../../docs/spec/14-standard-library/06-io-and-cli.md).

A case's output is captured, so it is never a terminal here.

| Case | Category | Check | About |
|---|---|---|---|
| [conformance: io-input-ends-with-none](../../../conformance/14-standard-library/io-input-ends-with-none.kav) | basic | positive | `false` under a test runner |
| n/a | forms | | not required for a function |
| n/a | layout | | made by the tool from the other cases (format.md); no line break changes what the call means |
| n/a | inputs | | it takes no arguments |
| n/a | types | | takes nothing and gives a `Bool`; it has no type parameter |
| [nest-plain-output-for-a-pipe](nest-plain-output-for-a-pipe.kav) | nest | positive | inside an `if` |
| n/a | chain | | it gives a `Bool`, which has no method to chain |
| [places-in-a-helper.cases.toml](../places-in-a-helper.cases.toml) | places | positive, 1 row | inside a helper function main calls: row `is_terminal` |
| [mix-with-match.cases.toml](../mix-with-match.cases.toml) | mix | positive, 1 row | matched against a pattern, with a default arm: row `is_terminal` |
| [mix-control-flow.cases.toml](../mix-control-flow.cases.toml) | mix | positive, 2 rows | in a tuple matched with a wildcard, and in a spawned task: rows `is_terminal-…` |
| n/a | edges | | it takes nothing, and a case's output is never a terminal |
| [misuse-a-stream-argument](misuse-a-stream-argument.kav) | misuse | negative | an argument passed to it |
| n/a | fails | | it gives a `Bool` for any output; 14.6 gives it no error and no panic |
| [recipes-progress-or-a-log](recipes-progress-or-a-log.kav) | recipes | positive | a progress line on a terminal, plain lines otherwise |
| [recipes-table-or-csv](recipes-table-or-csv.kav) | recipes | positive | a padded table on a terminal, CSV otherwise |
| [recipes-spinner-only-on-a-terminal](recipes-spinner-only-on-a-terminal.kav) | recipes | positive | a spinner only on a terminal; a pipe gets the summary |
| [stages-false-under-test](stages-false-under-test.kav) | stages | positive | Under kavach test the output goes to the test, not to a terminal, so io.is_terminal is false there on any machine. |
