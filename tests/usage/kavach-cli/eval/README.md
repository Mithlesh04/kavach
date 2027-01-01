# kavach-cli/eval

`kavach eval <expression>`: work out one expression and print it ([10.9](../../../../docs/spec/10-modules-and-packages/09-running-code-quickly.md)).

It checks and runs `fn main() { print(<expression>) }` in the interpreter, alone: no project, no `use`, the default settings. It prints the value as `print` does and ends with the program's exit code; an expression with an error ends with exit code 1. The project around a case is never read, so each case's own `src/main.kav` is not what runs.

| Case | Category | Check | About |
|---|---|---|---|
| [basic-sum](basic-sum.kav) | basic | positive | kavach eval works out one expression and prints its value. |
| [forms-kv-alias](forms-kv-alias.kav) | forms | positive | kv is a short alias for kavach, so kv eval works out the expression the same way. |
| [inputs.cases.toml](inputs.cases.toml) | inputs | positive, 9 rows | products, the order of `*` and `-`, parentheses, a list's length, a float, a range, text, a tuple, a comparison |
| [edges-text-in-a-list](edges-text-in-a-list.kav) | edges | positive | kavach eval prints its value as print does, so text inside a list is shown in quotes. |
| [edges-alone-not-the-project](edges-alone-not-the-project.kav) | edges | failure | kavach eval runs its expression alone, with no project, so a function of the project around it is an unknown name: exit code 1. |
| [edges-no-use](edges-no-use.kav) | edges | positive | An expression has no use line, so kavach eval brings in the standard module it names, std.math, by itself. |
| [misuse-two-expressions](misuse-two-expressions.kav) | misuse | failure | kavach eval takes one expression; a second one is an argument it doesn't take, so it prints its usage with exit code 2. |
| [misuse-sum-without-function](misuse-sum-without-function.kav) | misuse | failure | A list's sum takes the function that gives each item's number, so [1, 2, 3].sum() is an error, shown as kavach check shows one, with exit code 1. |
| [fails-panic-while-running](fails-panic-while-running.kav) | fails | failure | kavach eval ends as its program does: a division by zero worked out while running panics. |
| [mix.cases.toml](mix.cases.toml) | mix | positive, 5 rows | a range filtered by a lambda, an `if` in a lambda, a sum of a filtered range, `??` after `get`, lists in a list |
| [recipes-total-of-prices](recipes-total-of-prices.kav) | recipes | positive | A shop owner checks the total of three prices in cents from the shell with kavach eval, without writing a program. |
| [inputs-of-a-project.cases.toml](inputs-of-a-project.cases.toml) | inputs | positive, 3 rows | kavach {line} works out an expression with the project's own modules, or as if it stood in one of them. |
| n/a | chain | | its value is printed, not saved for a next command, and the spec gives no form of the error it shows |
| n/a | layout, types, nest, places | | a command line, not code: the shell splits its words, so it has no layout; it takes words, not typed values; it can't sit inside an expression; it runs from a shell, not from a place in code |
| n/a | stages | | `kavach eval` is no stage: a case with `Command:` runs it instead of the stages (format.md) |
| n/a | edges | | text with quotes in the expression: how a case's `Command:` line quotes for the shell is not fixed, so the cases use `String(…)` instead |
