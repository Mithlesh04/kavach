# kavach-cli/count

`kavach count <place>…` (`n`): lines of code, of comments and blank ([13.13](../../../../docs/spec/13-ai-tooling/13-places.md)).

| Case | Category | Check | About |
|---|---|---|---|
| [basic.cases.toml](basic.cases.toml) | basic | positive, 5 rows | kavach {line} prints how many lines are code, comments and blank, a row for each place. |
| [misuse.cases.toml](misuse.cases.toml) | misuse | failure, 1 row | kavach {line} names a module that isn't there, which is an error with exit code 1. |
| n/a | forms, inputs, edges, fails, chain, mix, recipes | | the exact answers and every way to use it are checked over real code in `tools/ai/tests/` and `tools/cli/tests/` |
| n/a | layout, types, nest, places | | a command line, not code: the shell splits its words, so it has no layout; it takes words, not typed values; it can't sit inside an expression; it runs from a shell, not from a place in code |
| n/a | stages | | `kavach count` is no stage: a case with `Command:` runs it instead of the stages (format.md) |
