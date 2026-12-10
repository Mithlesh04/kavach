# std.term.cyan

`term.cyan(s: String) -> String` gives `s` in cyan ([spec 14.13](../../../../docs/spec/14-standard-library/13-term.md)). When standard output is not a terminal, or `NO_COLOR` is set, it gives `s` unchanged. Usage cases run with their output captured, so they always see the plain text. It needs `Console`, a default capability.

| Case | Category | Check | About |
|---|---|---|---|
| [basic-give-a-hint](basic-give-a-hint.kav) | basic | positive | A cyan label in front of plain text prints as plain text |
| [conformance: term-every-style-is-plain-when-not-a-terminal](../../../conformance/14-standard-library/term-every-style-is-plain-when-not-a-terminal.kav) | basic | positive | Every color and style at once |
| n/a | forms | | One form: the text is the only argument |
| n/a | layout | | made by the tool from the other cases (format.md); no line break changes what the call means |
| [inputs.cases.toml](inputs.cases.toml) | inputs | positive, 4 rows | The text as a variable, an expression, a method result or a slice |
| n/a | types | | It takes and gives only `String` |
| [nest-inside-bold](nest-inside-bold.kav) | nest | positive | term.cyan inside term.bold: both give plain text |
| [chain-then-chars](chain-then-chars.kav) | chain | positive | `chars()` on the result has only the text's characters |
| [places-in-a-task](places-in-a-task.kav) | places | positive | Called in a task: `wait` gives the plain text |
| [mix-styles.matrix.toml](../mix-styles.matrix.toml) | mix | positive, 13 combinations | in `if`, `match` with a guard, `for` with `continue`, `while` with `break`, a function that can fail (`try`, `catch`), `??`, `?.` and `if let`, lambdas and a closure, a generic function with a bound, a record's method, named arguments with defaults, lists, dicts, tuples, sets, records, union variants, a frozen list and a channel: combinations `func=cyan` |
| [edges.cases.toml](edges.cases.toml) | edges | positive, 4 rows | Empty text, mixed scripts, symbols and 10,000 characters come back unchanged |
| [misuse-two-texts](misuse-two-texts.kav) | misuse | negative | term.cyan with two texts is refused |
| n/a | fails | | It never fails while running; the negative cases are `misuse` |
| [recipes-suggest-a-command](recipes-suggest-a-command.kav) | recipes | positive | The closest command suggested in cyan |
| [recipes-next-steps](recipes-next-steps.kav) | recipes | positive | Numbered next commands in cyan |
| [recipes-show-a-config](recipes-show-a-config.kav) | recipes | positive | Config keys in cyan, comments skipped |
| [stages-plain-under-test.cases.toml](../stages-plain-under-test.cases.toml), row `std.term.cyan` | stages | positive | under `kavach test` the output is not a terminal, so the text comes back unchanged |
