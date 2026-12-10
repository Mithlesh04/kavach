# std.term.gray

`term.gray(s: String) -> String` gives `s` in gray ([spec 14.13](../../../../docs/spec/14-standard-library/13-term.md)). When standard output is not a terminal, or `NO_COLOR` is set, it gives `s` unchanged. Usage cases run with their output captured, so they always see the plain text. It needs `Console`, a default capability.

| Case | Category | Check | About |
|---|---|---|---|
| [basic-count-skipped-tests](basic-count-skipped-tests.kav) | basic | positive | A gray word in front of plain text prints as plain text |
| [conformance: term-every-style-is-plain-when-not-a-terminal](../../../conformance/14-standard-library/term-every-style-is-plain-when-not-a-terminal.kav) | basic | positive | Every color and style at once |
| n/a | forms | | One form: the text is the only argument |
| n/a | layout | | made by the tool from the other cases (format.md); no line break changes what the call means |
| [inputs.cases.toml](inputs.cases.toml) | inputs | positive, 4 rows | The text as a variable, an expression, a method result or a slice |
| n/a | types | | It takes and gives only `String` |
| [nest-inside-list-items](nest-inside-list-items.kav) | nest | positive | term.gray called for two items of a list literal |
| [chain-then-remove-suffix](chain-then-remove-suffix.kav) | chain | positive | `remove_suffix` on the result sees the plain text's end |
| [places-in-a-task](places-in-a-task.kav) | places | positive | Called in a task: `wait` gives the plain text |
| [mix-styles.matrix.toml](../mix-styles.matrix.toml) | mix | positive, 13 combinations | in `if`, `match` with a guard, `for` with `continue`, `while` with `break`, a function that can fail (`try`, `catch`), `??`, `?.` and `if let`, lambdas and a closure, a generic function with a bound, a record's method, named arguments with defaults, lists, dicts, tuples, sets, records, union variants, a frozen list and a channel: combinations `func=gray` |
| [edges.cases.toml](edges.cases.toml) | edges | positive, 4 rows | Empty text, mixed scripts, symbols and 10,000 characters come back unchanged |
| [misuse-optional-text](misuse-optional-text.kav) | misuse | negative | An optional text in place of text is refused |
| n/a | fails | | It never fails while running; the negative cases are `misuse` |
| [recipes-grey-out-skipped-tests](recipes-grey-out-skipped-tests.kav) | recipes | positive | Skipped tests shown in gray |
| [recipes-comments-in-a-script](recipes-comments-in-a-script.kav) | recipes | positive | Comment lines of a numbered script in gray |
| [recipes-faded-times-in-a-log](recipes-faded-times-in-a-log.kav) | recipes | positive | Each log entry's time in gray, debug entries skipped |
| [stages-plain-under-test.cases.toml](../stages-plain-under-test.cases.toml), row `std.term.gray` | stages | positive | under `kavach test` the output is not a terminal, so the text comes back unchanged |
