# kavach-cli/output

`kavach output` (`p`): reads the whole output of the last command that ran with `--short`: some lines of it, or those with a text ([13.14](../../../../docs/spec/13-ai-tooling/14-run-a-part.md)).

| Case | Category | Check | About |
|---|---|---|---|
| [basic](basic.kav) | basic | positive | kavach output 2 prints the second line of the whole output that the last command with --short kept, and runs nothing again. |
| [misuse-nothing-kept](misuse-nothing-kept.kav) | misuse | failure | kavach output has nothing to show before a command ran with --short: exit code 1. |
| n/a | forms, inputs, edges, fails, chain, mix, recipes | | the exact answers and every way to use it are checked over real code in `tools/ai/tests/` and `tools/cli/tests/` |
| n/a | layout, types, nest, places | | a command line, not code: the shell splits its words, so it has no layout; it takes words, not typed values; it can't sit inside an expression; it runs from a shell, not from a place in code |
| n/a | stages | | `kavach output` is no stage: a case with `Command:` runs it instead of the stages (format.md) |
