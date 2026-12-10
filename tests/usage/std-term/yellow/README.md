# std.term.yellow

`term.yellow(s: String) -> String` gives `s` in yellow ([spec 14.13](../../../../docs/spec/14-standard-library/13-term.md)). When standard output is not a terminal, or `NO_COLOR` is set, it gives `s` unchanged. Usage cases run with their output captured, so they always see the plain text. It needs `Console`, a default capability.

| Case | Category | Check | About |
|---|---|---|---|
| [basic-warn-about-a-disk](basic-warn-about-a-disk.kav) | basic | positive | A yellow label in front of plain text prints as plain text |
| n/a | forms | | One form: the text is the only argument |
| n/a | layout | | made by the tool from the other cases (format.md); no line break changes what the call means |
| [inputs.cases.toml](inputs.cases.toml) | inputs | positive, 4 rows | The text as a variable, an expression, a method result or a slice |
| n/a | types | | It takes and gives only `String` |
| [nest-inside-a-template](nest-inside-a-template.kav) | nest | positive | A yellow word inside a text template |
| [chain-then-starts-with](chain-then-starts-with.kav) | chain | positive | `starts_with` on the result sees the plain text first |
| [places-in-a-task](places-in-a-task.kav) | places | positive | Called in a task: `wait` gives the plain text |
| [mix-styles.matrix.toml](../mix-styles.matrix.toml) | mix | positive, 13 combinations | in `if`, `match` with a guard, `for` with `continue`, `while` with `break`, a function that can fail (`try`, `catch`), `??`, `?.` and `if let`, lambdas and a closure, a generic function with a bound, a record's method, named arguments with defaults, lists, dicts, tuples, sets, records, union variants, a frozen list and a channel: combinations `func=yellow` |
| [edges.cases.toml](edges.cases.toml) | edges | positive, 4 rows | Empty text, mixed scripts, symbols and 10,000 characters come back unchanged |
| [misuse-float-for-text](misuse-float-for-text.kav) | misuse | negative | A `Float` in place of text is refused |
| [conformance: term-needs-console](../../../conformance/14-standard-library/term-needs-console/src/main.kav) | misuse | negative | In a package without default capabilities, `yellow` needs `uses Console` |
| n/a | fails | | It never fails while running; the negative cases are `misuse` |
| [recipes-warn-about-full-disks](recipes-warn-about-full-disks.kav) | recipes | positive | A yellow warning for each disk at least 90% full |
| [recipes-slow-requests](recipes-slow-requests.kav) | recipes | positive | Requests slowest first, slow ones marked in yellow |
| [recipes-expiring-certificates](recipes-expiring-certificates.kav) | recipes | positive | Certificates to renew soon in yellow, expired in red |
| [stages-plain-under-test.cases.toml](../stages-plain-under-test.cases.toml), row `std.term.yellow` | stages | positive | under `kavach test` the output is not a terminal, so the text comes back unchanged |
