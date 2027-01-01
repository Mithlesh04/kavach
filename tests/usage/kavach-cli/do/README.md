# kavach-cli/do

`kavach do "<commands>"`: several commands in one call, with `|`, `&&` and `;` between them ([13.15](../../../../docs/spec/13-ai-tooling/15-several-commands.md)).

| Case | Category | Check | About |
|---|---|---|---|
| [basic-find-then-read](basic-find-then-read.kav) | basic | positive | kavach do runs several commands: after a `\|` the next one reads what the first one found. |
| [forms-one-after-another](forms-one-after-another.kav) | forms | positive | After && the next command runs when the one before it worked; each answer comes under a line with its command. |
| [misuse-delete-after-a-pipe](misuse-delete-after-a-pipe.kav) | misuse | failure | A command that changes files is refused after a `\|`, and nothing runs. Exit code 1. |
| n/a | inputs, edges, fails, chain, mix, recipes | | the exact answers and every way to use it are checked over real code in `tools/ai/tests/` and `tools/cli/tests/` |
| n/a | layout, types, nest, places | | a command line, not code: the shell splits its words, so it has no layout; it takes words, not typed values; it can't sit inside an expression; it runs from a shell, not from a place in code |
| n/a | stages | | `kavach do` is no stage: a case with `Command:` runs it instead of the stages (format.md) |
