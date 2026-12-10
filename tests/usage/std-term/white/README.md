# std.term.white

`term.white(s: String) -> String` gives `s` in white ([spec 14.13](../../../../docs/spec/14-standard-library/13-term.md)). When standard output is not a terminal, or `NO_COLOR` is set, it gives `s` unchanged. Usage cases run with their output captured, so they always see the plain text. It needs `Console`, a default capability.

| Case | Category | Check | About |
|---|---|---|---|
| [basic-add-a-note](basic-add-a-note.kav) | basic | positive | A white label in front of plain text prints as plain text |
| [conformance: term-every-style-is-plain-when-not-a-terminal](../../../conformance/14-standard-library/term-every-style-is-plain-when-not-a-terminal.kav) | basic | positive | Every color and style at once |
| n/a | forms | | One form: the text is the only argument |
| n/a | layout | | made by the tool from the other cases (format.md); no line break changes what the call means |
| [inputs.cases.toml](inputs.cases.toml) | inputs | positive, 4 rows | The text as a variable, an expression, a method result or a slice |
| n/a | types | | It takes and gives only `String` |
| [nest-inside-a-match-arm](nest-inside-a-match-arm.kav) | nest | positive | term.white as the value of a `match` arm |
| [chain-then-pad-right](chain-then-pad-right.kav) | chain | positive | `pad_right` on the result counts only the text's characters |
| [places-in-a-task](places-in-a-task.kav) | places | positive | Called in a task: `wait` gives the plain text |
| [mix-styles.matrix.toml](../mix-styles.matrix.toml) | mix | positive, 13 combinations | in `if`, `match` with a guard, `for` with `continue`, `while` with `break`, a function that can fail (`try`, `catch`), `??`, `?.` and `if let`, lambdas and a closure, a generic function with a bound, a record's method, named arguments with defaults, lists, dicts, tuples, sets, records, union variants, a frozen list and a channel: combinations `func=white` |
| [edges.cases.toml](edges.cases.toml) | edges | positive, 4 rows | Empty text, mixed scripts, symbols and 10,000 characters come back unchanged |
| [misuse-int-for-text](misuse-int-for-text.kav) | misuse | negative | An `Int` in place of text is refused |
| n/a | fails | | It never fails while running; the negative cases are `misuse` |
| [recipes-show-settings](recipes-show-settings.kav) | recipes | positive | Settings listed with each value in white |
| [recipes-scoreboard](recipes-scoreboard.kav) | recipes | positive | Players ranked by score, names in white |
| [recipes-receipt-total](recipes-receipt-total.kav) | recipes | positive | Line amounts and the total in white |
| [stages-plain-under-test.cases.toml](../stages-plain-under-test.cases.toml), row `std.term.white` | stages | positive | under `kavach test` the output is not a terminal, so the text comes back unchanged |
