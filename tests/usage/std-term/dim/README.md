# std.term.dim

`term.dim(s: String) -> String` gives `s` faint ([spec 14.13](../../../../docs/spec/14-standard-library/13-term.md)). When standard output is not a terminal, or `NO_COLOR` is set, it gives `s` unchanged. Usage cases run with their output captured, so they always see the plain text. It needs `Console`, a default capability.

| Case | Category | Check | About |
|---|---|---|---|
| [basic-mark-a-cached-step](basic-mark-a-cached-step.kav) | basic | positive | A faint note after plain text prints as plain text |
| [conformance: term-every-style-is-plain-when-not-a-terminal](../../../conformance/14-standard-library/term-every-style-is-plain-when-not-a-terminal.kav) | basic | positive | Every color and style at once |
| n/a | forms | | One form: the text is the only argument |
| n/a | layout | | made by the tool from the other cases (format.md); no line break changes what the call means |
| [inputs.cases.toml](inputs.cases.toml) | inputs | positive, 4 rows | The text as a variable, an expression, a method result or a slice |
| n/a | types | | It takes and gives only `String` |
| [nest-inside-map](nest-inside-map.kav) | nest | positive | term.dim called in a lambda for each step |
| [chain-then-len](chain-then-len.kav) | chain | positive | The result's length is the text's own |
| [places-in-a-task](places-in-a-task.kav) | places | positive | Called in a task: `wait` gives the plain text |
| [mix-styles.matrix.toml](../mix-styles.matrix.toml) | mix | positive, 13 combinations | in `if`, `match` with a guard, `for` with `continue`, `while` with `break`, a function that can fail (`try`, `catch`), `??`, `?.` and `if let`, lambdas and a closure, a generic function with a bound, a record's method, named arguments with defaults, lists, dicts, tuples, sets, records, union variants, a frozen list and a channel: combinations `func=dim` |
| [edges.cases.toml](edges.cases.toml) | edges | positive, 4 rows | Empty text, mixed scripts, symbols and 10,000 characters come back unchanged |
| [misuse-int-for-text](misuse-int-for-text.kav) | misuse | negative | An `Int` in place of text is refused |
| n/a | fails | | It never fails while running; the negative cases are `misuse` |
| [recipes-show-cached-steps](recipes-show-cached-steps.kav) | recipes | positive | Build steps from the cache marked with a faint note |
| [recipes-hints-under-errors](recipes-hints-under-errors.kav) | recipes | positive | A faint hint under each error that has one, from an optional field |
| [recipes-unchanged-files-faded](recipes-unchanged-files-faded.kav) | recipes | positive | Unchanged files faint in a sync summary, both kinds counted |
| [stages-plain-under-test.cases.toml](../stages-plain-under-test.cases.toml), row `std.term.dim` | stages | positive | under `kavach test` the output is not a terminal, so the text comes back unchanged |
