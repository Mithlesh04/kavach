# std.term.style

`term.style(s: String, fg: Color? = none, bg: Color? = none) -> String` gives `s` in text color `fg` on background color `bg`, each when given ([spec 14.13](../../../../docs/spec/14-standard-library/13-term.md)). `Color` is `Black | Red | Green | Yellow | Blue | Magenta | Cyan | White | Gray`; background colors come only from `style`. When standard output is not a terminal, or `NO_COLOR` is set, it gives `s` unchanged. Usage cases run with their output captured, so they always see the plain text. It needs `Console`, a default capability.

| Case | Category | Check | About |
|---|---|---|---|
| [basic-badge-a-failure](basic-badge-a-failure.kav) | basic | positive | White on red, in front of plain text, prints as plain text |
| [conformance: term-style-is-plain-when-not-a-terminal](../../../conformance/14-standard-library/term-style-is-plain-when-not-a-terminal.kav) | basic | positive | `style` with and without colors gives plain text |
| n/a | forms | | The ways to give `fg` and `bg` are the `inputs` rows |
| n/a | layout | | made by the tool from the other cases (format.md); no line break changes what the call means |
| [inputs.cases.toml](inputs.cases.toml) | inputs | positive, 6 rows | Only `fg`, only `bg`, both, neither, an explicit `none`, a color picked from a list |
| n/a | types | | It takes `String` and `Color?` and gives `String`: the `inputs` and `misuse` cases cover them |
| [nest-bold-inside](nest-bold-inside.kav) | nest | positive | A bold word on a yellow background |
| [chain-then-upper](chain-then-upper.kav) | chain | positive | `upper` on the result changes the plain text |
| [places-in-a-task](places-in-a-task.kav) | places | positive | Called in a task: `wait` gives the plain text |
| [mix-styles.matrix.toml](../mix-styles.matrix.toml) | mix | positive, 13 combinations | in `if`, `match` with a guard, `for` with `continue`, `while` with `break`, a function that can fail (`try`, `catch`), `??`, `?.` and `if let`, lambdas and a closure, a generic function with a bound, a record's method, named arguments with defaults, lists, dicts, tuples, sets, records, union variants, a frozen list and a channel: combinations `func=style` |
| [edges.cases.toml](edges.cases.toml) | edges | positive, 3 rows | Empty text with both colors, the same color on itself, mixed-script text |
| [misuse-color-as-text](misuse-color-as-text.kav) | misuse | negative | A color written as text is refused: it is a `Color` |
| [misuse-no-text](misuse-no-text.kav) | misuse | negative | Colors without the text to style are refused |
| n/a | fails | | It never fails while running; the negative cases are `misuse` |
| [recipes-badge-each-job](recipes-badge-each-job.kav) | recipes | positive | A `PASS` or `FAIL` badge in front of each job |
| [recipes-badges-from-a-union](recipes-badges-from-a-union.kav) | recipes | positive | A badge per union variant, matched |
| [recipes-heat-row](recipes-heat-row.kav) | recipes | positive | A background per load level, given only `bg` |
| [stages-plain-under-test.cases.toml](../stages-plain-under-test.cases.toml), row `std.term.style` | stages | positive | under `kavach test` the output is not a terminal, so the text comes back unchanged |
