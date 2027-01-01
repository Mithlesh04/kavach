# kavach-cli/read

`kavach read <place>…` (`r`): the lines of any part of the program, by name or by line numbers, each under a line with its mark ([13.13](../../../../docs/spec/13-ai-tooling/13-places.md)).

| Case | Category | Check | About |
|---|---|---|---|
| [basic.cases.toml](basic.cases.toml) | basic | positive, 10 rows | kavach read {line} prints each place under a line with its module, its lines and its mark. |
| [misuse.cases.toml](misuse.cases.toml) | misuse | failure, 3 rows | kavach {line} names nothing that is there, which is an error with exit code 1. |
| n/a | forms, inputs, edges, fails, chain, mix, recipes | | the exact answers and every way to use it are checked over real code in `tools/ai/tests/` and `tools/cli/tests/` |
| n/a | layout, types, nest, places | | a command line, not code: the shell splits its words, so it has no layout; it takes words, not typed values; it can't sit inside an expression; it runs from a shell, not from a place in code |
| n/a | stages | | `kavach read` is no stage: a case with `Command:` runs it instead of the stages (format.md) |
