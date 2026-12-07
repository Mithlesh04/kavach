# std.term.italic

`term.italic(s: String) -> String` gives `s` in italics ([spec 14.13](../../../../docs/spec/14-standard-library/13-term.md)). When standard output is not a terminal, or `NO_COLOR` is set, it gives `s` unchanged. Usage cases run with their output captured, so they always see the plain text. It needs `Console`, a default capability.

| Case | Category | Check | About |
|---|---|---|---|
| [basic-mark-a-draft](basic-mark-a-draft.kav) | basic | positive | An italic word in front of plain text prints as plain text |
| [inputs.cases.toml](inputs.cases.toml) | inputs | positive, 4 rows | The text as a variable, an expression, a method result or a slice |
| [nest-italic-inside-italic](nest-italic-inside-italic.kav) | nest | positive | term.italic inside term.italic: the inner one ends only itself |
| [chain-then-title](chain-then-title.kav) | chain | positive | `title` on the result changes the plain text |
| [edges.cases.toml](edges.cases.toml) | edges | positive, 4 rows | Empty text, Hindi, symbols and 10,000 characters come back unchanged |
| [misuse-bool-for-text](misuse-bool-for-text.kav) | misuse | negative | A `Bool` in place of text is refused |
| [conformance: term-every-style-is-plain-when-not-a-terminal](../../../conformance/14-standard-library/term-every-style-is-plain-when-not-a-terminal.kav) | basic | positive | Every color and style at once |
| [places-in-a-task](places-in-a-task.kav) | places | positive | Called in a task: `wait` gives the plain text |
| [recipes-list-book-titles](recipes-list-book-titles.kav) | recipes | positive | Book titles in italics |
| n/a | forms | | One form: the text is the only argument |
| n/a | types | | It takes and gives only `String` |
| n/a | mix | | Covered by the `nest` and `recipes` cases, which use `if`, `match`, `for`, lambdas and templates |
| n/a | fails | | It never fails while running; the negative cases are `misuse` |
| [stages-plain-under-test.cases.toml](../stages-plain-under-test.cases.toml), row `std.term.italic` | stages | positive | under `kavach test` the output is not a terminal, so the text comes back unchanged |
