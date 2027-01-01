# kavach-cli/delete

`kavach delete <file or folder>` (`rm`): refused while something uses it ([13.13](../../../../docs/spec/13-ai-tooling/13-places.md)).

| Case | Category | Check | About |
|---|---|---|---|
| [basic-unused-module](basic-unused-module.kav) | basic | positive | kavach delete prices deletes a module that nothing uses, and the program still runs. |
| [basic-parameter](basic-parameter.kav) | basic | positive | kavach delete total_paid.extra takes a parameter away together with its argument in every call. |
| [misuse.cases.toml](misuse.cases.toml) | misuse | failure, 4 rows | kavach {line} deletes nothing: another file uses the module, or the program starts there. |
| n/a | forms, inputs, edges, fails, chain, mix, recipes | | the exact answers and every way to use it are checked over real code in `tools/ai/tests/` and `tools/cli/tests/` |
| n/a | layout, types, nest, places | | a command line, not code: the shell splits its words, so it has no layout; it takes words, not typed values; it can't sit inside an expression; it runs from a shell, not from a place in code |
| n/a | stages | | `kavach delete` is no stage: a case with `Command:` runs it instead of the stages (format.md) |
