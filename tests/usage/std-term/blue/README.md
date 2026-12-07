# std.term.blue

`term.blue(s: String) -> String` gives `s` in blue ([spec 14.13](../../../../docs/spec/14-standard-library/13-term.md)). When standard output is not a terminal, or `NO_COLOR` is set, it gives `s` unchanged. Usage cases run with their output captured, so they always see the plain text. It needs `Console`, a default capability.

| Case | Category | Check | About |
|---|---|---|---|
| [basic-tag-an-info-line](basic-tag-an-info-line.kav) | basic | positive | A blue tag in front of plain text prints as plain text |
| [inputs.cases.toml](inputs.cases.toml) | inputs | positive, 4 rows | The text as a variable, an expression, a method result or a slice |
| [nest-inside-a-lambda](nest-inside-a-lambda.kav) | nest | positive | term.blue called in a lambda for each item of a list |
| [chain-then-repeat](chain-then-repeat.kav) | chain | positive | `repeat` on the result repeats the plain text |
| [edges.cases.toml](edges.cases.toml) | edges | positive, 4 rows | Empty text, Hindi, symbols and 10,000 characters come back unchanged |
| [misuse-list-for-text](misuse-list-for-text.kav) | misuse | negative | A list of text in place of text is refused |
| [conformance: term-every-style-is-plain-when-not-a-terminal](../../../conformance/14-standard-library/term-every-style-is-plain-when-not-a-terminal.kav) | basic | positive | Every color and style at once |
| [places-in-a-task](places-in-a-task.kav) | places | positive | Called in a task: `wait` gives the plain text |
| [recipes-log-info-lines](recipes-log-info-lines.kav) | recipes | positive | A logging function that tags lines with a blue `[info]` |
| n/a | forms | | One form: the text is the only argument |
| n/a | types | | It takes and gives only `String` |
| n/a | mix | | Covered by the `nest` and `recipes` cases, which use `if`, `match`, `for`, lambdas and templates |
| n/a | fails | | It never fails while running; the negative cases are `misuse` |
| [stages-plain-under-test.cases.toml](../stages-plain-under-test.cases.toml), row `std.term.blue` | stages | positive | under `kavach test` the output is not a terminal, so the text comes back unchanged |
