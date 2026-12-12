# kavach-cli/svd

`kavach svd <file.svd>`: print a Kavach module of typed register blocks for the chip a CMSIS-SVD file describes ([10.5](../../../../docs/spec/10-modules-and-packages/05-command-line.md), [6.5](../../../../docs/spec/06-memory.md)). The module's text isn't fixed beyond its names, so cases check the exit code.

| Case | Category | Check | About |
|---|---|---|---|
| [basic-one-peripheral](basic-one-peripheral.kav) | basic | positive | kavach svd chip.svd prints a Kavach module of typed register blocks for one GPIO peripheral, and ends with exit code 0. |
| [edges-dim-derived-and-keyword](edges-dim-derived-and-keyword.kav) | edges | positive | kavach svd reads a register with dim, a peripheral derived from another, a write-only register and a field named like a keyword. |
| [misuse-two-files](misuse-two-files.kav) | misuse | failure | kavach svd reads one SVD file; a second file is an argument it doesn't take, so it prints its usage with exit code 2. |
| n/a | recipes | | save the module and use it: a case can't save a command's output to a file |
| n/a | misuse | | a file that isn't SVD: the spec gives no exit code |
| [forms-kv-alias](forms-kv-alias.kav) | forms | positive | kv is a short alias for kavach, so kv svd prints the same module and ends with exit code 0. |
| [inputs-file-in-a-folder](inputs-file-in-a-folder.kav) | inputs | positive | kavach svd takes the path of an SVD file in another folder, with any name, and ends with exit code 0. |
| n/a | fails | | an SVD file it can't read: the spec gives no exit code (see misuse) |
| n/a | chain, mix | | the module goes to standard output, which no later command reads, and a case can't save it to use it; no setting changes it |
| n/a | layout, types, nest, places | | a command line, not code: the shell splits its words, so it has no layout; it takes words, not typed values; it can't sit inside an expression; it runs from a shell, not from a place in code |
| n/a | stages | | `kavach svd` is no stage: a case with `Command:` runs it instead of the stages (format.md) |
