# kavach-cli/move

`kavach move <from> <to>` (`mv`): moves a file, a folder, a module or a declaration, and every use follows ([13.13](../../../../docs/spec/13-ai-tooling/13-places.md)). Moves of made-up projects are in `tools/cli/tests/moves.rs`.

| Case | Category | Check | About |
|---|---|---|---|
| [basic-declaration](basic-declaration.kav) | basic | positive | kavach move orders.fee prices moves one constant to a module it makes, and the program that used it names it there. |
| [basic-module](basic-module.kav) | basic | positive | kavach move orders shop.orders moves the module's file, and every use of it follows. |
| [chain-move-then-run](chain-move-then-run.kav) | chain | positive | A program prints the same after a constant of it moved to another module. |
| [forms-short-form](forms-short-form.kav) | forms | positive | kavach mv is the short form of kavach move, and --dry-run changes no file. |
| [misuse-name-taken](misuse-name-taken.kav) | misuse | failure | kavach move doesn't move a module over one that is there: nothing changes, with exit code 1. |
| n/a | inputs, edges, fails, mix, recipes | | the exact answers and every way to use it are checked over real code in `tools/ai/tests/` and `tools/cli/tests/` |
| n/a | layout, types, nest, places | | a command line, not code: the shell splits its words, so it has no layout; it takes words, not typed values; it can't sit inside an expression; it runs from a shell, not from a place in code |
| n/a | stages | | `kavach move` is no stage: a case with `Command:` runs it instead of the stages (format.md) |
