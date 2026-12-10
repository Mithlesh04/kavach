# std.term.red

`term.red(s: String) -> String` gives `s` in red ([spec 14.13](../../../../docs/spec/14-standard-library/13-term.md)). When standard output is not a terminal, or `NO_COLOR` is set, it gives `s` unchanged. Usage cases run with their output captured, so they always see the plain text. It needs `Console`, a default capability.

| Case | Category | Check | About |
|---|---|---|---|
| [basic-label-a-failure](basic-label-a-failure.kav) | basic | positive | A red label in front of plain text prints as plain text |
| [conformance: term-every-style-is-plain-when-not-a-terminal](../../../conformance/14-standard-library/term-every-style-is-plain-when-not-a-terminal.kav) | basic | positive | Every color and style at once, and styles nested |
| [conformance: term-colors-are-off-when-not-a-terminal](../../../conformance/14-standard-library/term-colors-are-off-when-not-a-terminal.kav) | basic | positive | Colors are off when output is not a terminal |
| n/a | forms | | One form: the text is the only argument |
| n/a | layout | | made by the tool from the other cases (format.md); no line break changes what the call means |
| [inputs.cases.toml](inputs.cases.toml) | inputs | positive, 4 rows | The text as a variable, an expression, a method result or a slice |
| n/a | types | | It takes and gives only `String` |
| [nest-inside-a-list](nest-inside-a-list.kav) | nest | positive | A red item inside a list that is joined |
| [chain-length-counts-plain-text](chain-length-counts-plain-text.kav) | chain | positive | The result's length is the text's own: no escape codes |
| [places-in-a-task](places-in-a-task.kav) | places | positive | Called in a task: `wait` gives the plain text |
| [mix-styles.matrix.toml](../mix-styles.matrix.toml) | mix | positive, 13 combinations | in `if`, `match` with a guard, `for` with `continue`, `while` with `break`, a function that can fail (`try`, `catch`), `??`, `?.` and `if let`, lambdas and a closure, a generic function with a bound, a record's method, named arguments with defaults, lists, dicts, tuples, sets, records, union variants, a frozen list and a channel: combinations `func=red` |
| [edges.cases.toml](edges.cases.toml) | edges | positive, 4 rows | Empty text, mixed scripts, symbols and 10,000 characters come back unchanged |
| [misuse-number-for-text](misuse-number-for-text.kav) | misuse | negative | A number in place of text is refused |
| n/a | fails | | It never fails while running; the negative cases are `misuse` |
| [recipes-report-failed-checks](recipes-report-failed-checks.kav) | recipes | positive | A check report with each failure labelled in red |
| [recipes-overdue-invoices](recipes-overdue-invoices.kav) | recipes | positive | Invoices over 30 days late marked in red and counted |
| [recipes-check-a-sign-up-form](recipes-check-a-sign-up-form.kav) | recipes | positive | Each field with a problem named in red |
| [stages-plain-under-test.cases.toml](../stages-plain-under-test.cases.toml), row `std.term.red` | stages | positive | under `kavach test` the output is not a terminal, so the text comes back unchanged |
