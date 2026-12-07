# kavach-cli/context

`kavach context <name> [--budget N]`: a function's code with the outline of what it uses ([13.4](../../../../docs/spec/13-ai-tooling.md), [13.9](../../../../docs/spec/13-ai-tooling.md)). Its output's form is an open question of chapter 13, so cases check the exit code.

| Case | Category | Check | About |
|---|---|---|---|
| [basic.cases.toml](basic.cases.toml) | basic | positive, 3 rows | a name with its module, with `--budget`, and a plain name one module declares |
| [misuse-unknown-option](misuse-unknown-option.kav) | misuse | failure | The token budget is --budget; kavach context has no --tokens, so it prints its usage with exit code 2. |
| n/a | misuse | | a plain name several modules declare: an error that lists the full names, but the spec gives no exit code |
