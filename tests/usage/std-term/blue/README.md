# std.term.blue

`term.blue(s: String) -> String` gives `s` in blue ([spec 14.13](../../../../docs/spec/14-standard-library/13-term.md)). When standard output is not a terminal, or `NO_COLOR` is set, it gives `s` unchanged. Usage cases run with their output captured, so they always see the plain text. It needs `Console`, a default capability.

| Case | Category | Check | About |
|---|---|---|---|
| [basic-tag-an-info-line](basic-tag-an-info-line.kav) | basic | positive | A blue tag in front of plain text prints as plain text |
| [conformance: term-every-style-is-plain-when-not-a-terminal](../../../conformance/14-standard-library/term-every-style-is-plain-when-not-a-terminal.kav) | basic | positive | Every color and style at once |
| n/a | forms | | One form: the text is the only argument |
| n/a | layout | | made by the tool from the other cases (format.md); no line break changes what the call means |
| [inputs.cases.toml](inputs.cases.toml) | inputs | positive, 4 rows | The text as a variable, an expression, a method result or a slice |
| n/a | types | | It takes and gives only `String` |
| [nest-inside-a-lambda](nest-inside-a-lambda.kav) | nest | positive | term.blue called in a lambda for each item of a list |
| [chain-then-repeat](chain-then-repeat.kav) | chain | positive | `repeat` on the result repeats the plain text |
| [places-in-a-task](places-in-a-task.kav) | places | positive | Called in a task: `wait` gives the plain text |
| [mix-styles.matrix.toml](../mix-styles.matrix.toml) | mix | positive, 13 combinations | in `if`, `match` with a guard, `for` with `continue`, `while` with `break`, a function that can fail (`try`, `catch`), `??`, `?.` and `if let`, lambdas and a closure, a generic function with a bound, a record's method, named arguments with defaults, lists, dicts, tuples, sets, records, union variants, a frozen list and a channel: combinations `func=blue` |
| [edges.cases.toml](edges.cases.toml) | edges | positive, 4 rows | Empty text, mixed scripts, symbols and 10,000 characters come back unchanged |
| [misuse-list-for-text](misuse-list-for-text.kav) | misuse | negative | A list of text in place of text is refused |
| n/a | fails | | It never fails while running; the negative cases are `misuse` |
| [recipes-log-info-lines](recipes-log-info-lines.kav) | recipes | positive | A logging function that tags lines with a blue `[info]` |
| [recipes-links-in-a-help-text](recipes-links-in-a-help-text.kav) | recipes | positive | Each link in a help text in blue |
| [recipes-shopping-list-by-shop](recipes-shopping-list-by-shop.kav) | recipes | positive | Shop names in bold blue, styles nested, items under them |
| [stages-plain-under-test.cases.toml](../stages-plain-under-test.cases.toml), row `std.term.blue` | stages | positive | under `kavach test` the output is not a terminal, so the text comes back unchanged |
