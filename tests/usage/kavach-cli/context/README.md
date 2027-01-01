# kavach-cli/context

`kavach context <name> [--budget N]`: a function's code with the outline of what it uses ([13.4](../../../../docs/spec/13-ai-tooling/README.md), [13.9](../../../../docs/spec/13-ai-tooling/README.md)). Its output's form is an open question of chapter 13, so cases check the exit code.

| Case | Category | Check | About |
|---|---|---|---|
| [basic.cases.toml](basic.cases.toml) | basic | positive, 3 rows | a name with its module, with `--budget`, and a plain name one module declares |
| [misuse-unknown-option](misuse-unknown-option.kav) | misuse | failure | The token budget is --budget; kavach context has no --tokens, so it prints its usage with exit code 2. |
| n/a | misuse | | a plain name several modules declare: an error that lists the full names, but the spec gives no exit code |
| [forms-kv-alias](forms-kv-alias.kav) | forms | positive | kv is a short alias for kavach, so kv context gives the same context and ends with exit code 0. |
| [chain-after-query](chain-after-query.kav) | chain | positive | kavach query writes the project's index, and kavach context after it answers from that index, ending with exit code 0. |
| [inputs-file-outside-a-project](inputs-file-outside-a-project.kav) | inputs | positive | kavach context takes a name and a file outside any project, which it checks on every call as it has no index. |
| n/a | edges | | a budget too small for even the function's own code: 13.4 says it stops at the budget, not what it gives then |
| n/a | fails | | a name no module declares, and a program with errors (13.9: it shows the errors): the spec gives neither an exit code |
| n/a | mix, recipes | | a mix or a recipe would read its answer, whose form is an open question of chapter 13 |
| n/a | layout, types, nest, places | | a command line, not code: the shell splits its words, so it has no layout; it takes words, not typed values; it can't sit inside an expression; it runs from a shell, not from a place in code |
| n/a | stages | | `kavach context` is no stage: a case with `Command:` runs it instead of the stages (format.md) |
