# std.term.italic

`term.italic(s: String) -> String` gives `s` in italics ([spec 14.13](../../../../docs/spec/14-standard-library/13-term.md)). When standard output is not a terminal, or `NO_COLOR` is set, it gives `s` unchanged. Usage cases run with their output captured, so they always see the plain text. It needs `Console`, a default capability.

| Case | Category | Check | About |
|---|---|---|---|
| [basic-mark-a-draft](basic-mark-a-draft.kav) | basic | positive | An italic word in front of plain text prints as plain text |
| [conformance: term-every-style-is-plain-when-not-a-terminal](../../../conformance/14-standard-library/term-every-style-is-plain-when-not-a-terminal.kav) | basic | positive | Every color and style at once |
| n/a | forms | | One form: the text is the only argument |
| n/a | layout | | made by the tool from the other cases (format.md); no line break changes what the call means |
| [inputs.cases.toml](inputs.cases.toml) | inputs | positive, 4 rows | The text as a variable, an expression, a method result or a slice |
| n/a | types | | It takes and gives only `String` |
| [nest-italic-inside-italic](nest-italic-inside-italic.kav) | nest | positive | term.italic inside term.italic: the inner one ends only itself |
| [chain-then-title](chain-then-title.kav) | chain | positive | `title` on the result changes the plain text |
| [places-in-a-task](places-in-a-task.kav) | places | positive | Called in a task: `wait` gives the plain text |
| [mix-styles.matrix.toml](../mix-styles.matrix.toml) | mix | positive, 13 combinations | in `if`, `match` with a guard, `for` with `continue`, `while` with `break`, a function that can fail (`try`, `catch`), `??`, `?.` and `if let`, lambdas and a closure, a generic function with a bound, a record's method, named arguments with defaults, lists, dicts, tuples, sets, records, union variants, a frozen list and a channel: combinations `func=italic` |
| [edges.cases.toml](edges.cases.toml) | edges | positive, 4 rows | Empty text, mixed scripts, symbols and 10,000 characters come back unchanged |
| [misuse-bool-for-text](misuse-bool-for-text.kav) | misuse | negative | A `Bool` in place of text is refused |
| n/a | fails | | It never fails while running; the negative cases are `misuse` |
| [recipes-list-book-titles](recipes-list-book-titles.kav) | recipes | positive | Book titles in italics |
| [recipes-short-quotes](recipes-short-quotes.kav) | recipes | positive | Short quotes, each author in italics |
| [recipes-books-by-year](recipes-books-by-year.kav) | recipes | positive | Books grouped by year, titles in italics |
| [stages-plain-under-test.cases.toml](../stages-plain-under-test.cases.toml), row `std.term.italic` | stages | positive | under `kavach test` the output is not a terminal, so the text comes back unchanged |
