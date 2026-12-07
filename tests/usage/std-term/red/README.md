# std.term.red

`term.red(s: String) -> String` gives `s` in red ([spec 14.13](../../../../docs/spec/14-standard-library/13-term.md)). When standard output is not a terminal, or `NO_COLOR` is set, it gives `s` unchanged. Usage cases run with their output captured, so they always see the plain text. It needs `Console`, a default capability.

| Case | Category | Check | About |
|---|---|---|---|
| [basic-label-a-failure](basic-label-a-failure.kav) | basic | positive | A red label in front of plain text prints as plain text |
| [inputs.cases.toml](inputs.cases.toml) | inputs | positive, 4 rows | The text as a variable, an expression, a method result or a slice |
| [nest-inside-a-list](nest-inside-a-list.kav) | nest | positive | A red item inside a list that is joined |
| [chain-length-counts-plain-text](chain-length-counts-plain-text.kav) | chain | positive | The result's length is the text's own: no escape codes |
| [edges.cases.toml](edges.cases.toml) | edges | positive, 4 rows | Empty text, Hindi, symbols and 10,000 characters come back unchanged |
| [misuse-number-for-text](misuse-number-for-text.kav) | misuse | negative | A number in place of text is refused |
| [conformance: term-every-style-is-plain-when-not-a-terminal](../../../conformance/14-standard-library/term-every-style-is-plain-when-not-a-terminal.kav) | basic | positive | Every color and style at once, and styles nested |
| [conformance: term-colors-are-off-when-not-a-terminal](../../../conformance/14-standard-library/term-colors-are-off-when-not-a-terminal.kav) | basic | positive | Colors are off when output is not a terminal |
| [places-in-a-task](places-in-a-task.kav) | places | positive | Called in a task: `wait` gives the plain text |
| [recipes-report-failed-checks](recipes-report-failed-checks.kav) | recipes | positive | A check report with each failure labelled in red |
| n/a | forms | | One form: the text is the only argument |
| n/a | types | | It takes and gives only `String` |
| n/a | mix | | Covered by the `nest` and `recipes` cases, which use `if`, `match`, `for`, lambdas and templates |
| n/a | fails | | It never fails while running; the negative cases are `misuse` |
| [stages-plain-under-test.cases.toml](../stages-plain-under-test.cases.toml), row `std.term.red` | stages | positive | under `kavach test` the output is not a terminal, so the text comes back unchanged |
