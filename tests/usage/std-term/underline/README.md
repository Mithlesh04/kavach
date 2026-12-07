# std.term.underline

`term.underline(s: String) -> String` gives `s` underlined ([spec 14.13](../../../../docs/spec/14-standard-library/13-term.md)). When standard output is not a terminal, or `NO_COLOR` is set, it gives `s` unchanged. Usage cases run with their output captured, so they always see the plain text. It needs `Console`, a default capability.

| Case | Category | Check | About |
|---|---|---|---|
| [basic-underline-a-heading](basic-underline-a-heading.kav) | basic | positive | An underlined heading prints as plain text |
| [inputs.cases.toml](inputs.cases.toml) | inputs | positive, 4 rows | The text as a variable, an expression, a method result or a slice |
| [nest-bold-inside](nest-bold-inside.kav) | nest | positive | term.bold inside term.underline: both give plain text |
| [chain-then-upper](chain-then-upper.kav) | chain | positive | `upper` on the result changes the plain text |
| [edges.cases.toml](edges.cases.toml) | edges | positive, 4 rows | Empty text, Hindi, symbols and 10,000 characters come back unchanged |
| [misuse-two-texts](misuse-two-texts.kav) | misuse | negative | term.underline with two texts is refused |
| [conformance: term-every-style-is-plain-when-not-a-terminal](../../../conformance/14-standard-library/term-every-style-is-plain-when-not-a-terminal.kav) | basic | positive | Every color and style at once |
| [places-in-a-task](places-in-a-task.kav) | places | positive | Called in a task: `wait` gives the plain text |
| [recipes-number-the-sections](recipes-number-the-sections.kav) | recipes | positive | A numbered table of contents with underlined names |
| n/a | forms | | One form: the text is the only argument |
| n/a | types | | It takes and gives only `String` |
| n/a | mix | | Covered by the `nest` and `recipes` cases, which use `if`, `match`, `for`, lambdas and templates |
| n/a | fails | | It never fails while running; the negative cases are `misuse` |
| [stages-plain-under-test.cases.toml](../stages-plain-under-test.cases.toml), row `std.term.underline` | stages | positive | under `kavach test` the output is not a terminal, so the text comes back unchanged |
