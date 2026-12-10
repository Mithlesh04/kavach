# std.term.black

`term.black(s: String) -> String` gives `s` in black ([spec 14.13](../../../../docs/spec/14-standard-library/13-term.md)). When standard output is not a terminal, or `NO_COLOR` is set, it gives `s` unchanged. Usage cases run with their output captured, so they always see the plain text. It needs `Console`, a default capability.

| Case | Category | Check | About |
|---|---|---|---|
| [basic-show-a-version](basic-show-a-version.kav) | basic | positive | A black version number prints as plain text |
| [conformance: term-every-style-is-plain-when-not-a-terminal](../../../conformance/14-standard-library/term-every-style-is-plain-when-not-a-terminal.kav) | basic | positive | Every color and style at once |
| n/a | forms | | One form: the text is the only argument |
| n/a | layout | | made by the tool from the other cases (format.md); no line break changes what the call means |
| [inputs.cases.toml](inputs.cases.toml) | inputs | positive, 4 rows | The text as a variable, an expression, a method result or a slice |
| n/a | types | | It takes and gives only `String` |
| [nest-inside-style](nest-inside-style.kav) | nest | positive | term.black inside term.style with a background |
| [chain-then-split](chain-then-split.kav) | chain | positive | `split` on the result splits the plain text |
| [places-in-a-task](places-in-a-task.kav) | places | positive | Called in a task: `wait` gives the plain text |
| [mix-styles.matrix.toml](../mix-styles.matrix.toml) | mix | positive, 13 combinations | in `if`, `match` with a guard, `for` with `continue`, `while` with `break`, a function that can fail (`try`, `catch`), `??`, `?.` and `if let`, lambdas and a closure, a generic function with a bound, a record's method, named arguments with defaults, lists, dicts, tuples, sets, records, union variants, a frozen list and a channel: combinations `func=black` |
| [edges.cases.toml](edges.cases.toml) | edges | positive, 4 rows | Empty text, mixed scripts, symbols and 10,000 characters come back unchanged |
| [misuse-bytes-for-text](misuse-bytes-for-text.kav) | misuse | negative | `Bytes` in place of text is refused |
| n/a | fails | | It never fails while running; the negative cases are `misuse` |
| [recipes-list-package-versions](recipes-list-package-versions.kav) | recipes | positive | A list of packages with each version in black |
| [recipes-week-calendar](recipes-week-calendar.kav) | recipes | positive | Weekdays in black, the weekend in red, picked by a `match` guard |
| [recipes-ledger-balances](recipes-ledger-balances.kav) | recipes | positive | Zero balances in black, debts in red, credits in green |
| [stages-plain-under-test.cases.toml](../stages-plain-under-test.cases.toml), row `std.term.black` | stages | positive | under `kavach test` the output is not a terminal, so the text comes back unchanged |
