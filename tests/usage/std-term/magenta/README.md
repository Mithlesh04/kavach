# std.term.magenta

`term.magenta(s: String) -> String` gives `s` in magenta ([spec 14.13](../../../../docs/spec/14-standard-library/13-term.md)). When standard output is not a terminal, or `NO_COLOR` is set, it gives `s` unchanged. Usage cases run with their output captured, so they always see the plain text. It needs `Console`, a default capability.

| Case | Category | Check | About |
|---|---|---|---|
| [basic-tag-a-debug-line](basic-tag-a-debug-line.kav) | basic | positive | A magenta tag in front of plain text prints as plain text |
| [conformance: term-every-style-is-plain-when-not-a-terminal](../../../conformance/14-standard-library/term-every-style-is-plain-when-not-a-terminal.kav) | basic | positive | Every color and style at once |
| n/a | forms | | One form: the text is the only argument |
| n/a | layout | | made by the tool from the other cases (format.md); no line break changes what the call means |
| [inputs.cases.toml](inputs.cases.toml) | inputs | positive, 4 rows | The text as a variable, an expression, a method result or a slice |
| n/a | types | | It takes and gives only `String` |
| [nest-inside-a-function](nest-inside-a-function.kav) | nest | positive | term.magenta as the value a function gives |
| [chain-then-contains](chain-then-contains.kav) | chain | positive | `contains` on the result finds the plain text |
| [places-in-a-task](places-in-a-task.kav) | places | positive | Called in a task: `wait` gives the plain text |
| [mix-styles.matrix.toml](../mix-styles.matrix.toml) | mix | positive, 13 combinations | in `if`, `match` with a guard, `for` with `continue`, `while` with `break`, a function that can fail (`try`, `catch`), `??`, `?.` and `if let`, lambdas and a closure, a generic function with a bound, a record's method, named arguments with defaults, lists, dicts, tuples, sets, records, union variants, a frozen list and a channel: combinations `func=magenta` |
| [edges.cases.toml](edges.cases.toml) | edges | positive, 4 rows | Empty text, mixed scripts, symbols and 10,000 characters come back unchanged |
| [misuse-no-text](misuse-no-text.kav) | misuse | negative | term.magenta without its text is refused |
| n/a | fails | | It never fails while running; the negative cases are `misuse` |
| [recipes-highlight-a-search-word](recipes-highlight-a-search-word.kav) | recipes | positive | Matching log lines with the search word in magenta |
| [recipes-highlight-tags](recipes-highlight-tags.kav) | recipes | positive | `#tags` in magenta, then counted |
| [recipes-list-differences](recipes-list-differences.kav) | recipes | positive | Removed and added items marked with a magenta sign |
| [stages-plain-under-test.cases.toml](../stages-plain-under-test.cases.toml), row `std.term.magenta` | stages | positive | under `kavach test` the output is not a terminal, so the text comes back unchanged |
