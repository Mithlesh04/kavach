# kavach-cli/callers

`kavach callers <name>` (`u`): every use of a name ([13.13](../../../../docs/spec/13-ai-tooling/13-places.md)).

| Case | Category | Check | About |
|---|---|---|---|
| [basic.cases.toml](basic.cases.toml) | basic | positive, 3 rows | kavach {line} lists every use of a name, with what the line says. |
| [misuse.cases.toml](misuse.cases.toml) | misuse | failure, 1 row | kavach {line} names nothing that is declared, which is an error with exit code 1. |
| n/a | forms, inputs, edges, fails, chain, mix, recipes | | the exact answers and every way to use it are checked over real code in `tools/ai/tests/` and `tools/cli/tests/` |
| n/a | layout, types, nest, places | | a command line, not code: the shell splits its words, so it has no layout; it takes words, not typed values; it can't sit inside an expression; it runs from a shell, not from a place in code |
| n/a | stages | | `kavach callers` is no stage: a case with `Command:` runs it instead of the stages (format.md) |
