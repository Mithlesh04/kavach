# kavach-cli/svd

`kavach svd <file.svd>`: print a Kavach module of typed register blocks for the chip a CMSIS-SVD file describes ([10.5](../../../../docs/spec/10-modules-and-packages/05-command-line.md), [6.5](../../../../docs/spec/06-memory.md)). The module's text isn't fixed beyond its names, so cases check the exit code.

| Case | Category | Check | About |
|---|---|---|---|
| [basic-one-peripheral](basic-one-peripheral.kav) | basic | positive | kavach svd chip.svd prints a Kavach module of typed register blocks for one GPIO peripheral, and ends with exit code 0. |
| [edges-dim-derived-and-keyword](edges-dim-derived-and-keyword.kav) | edges | positive | kavach svd reads a register with dim, a peripheral derived from another, a write-only register and a field named like a keyword. |
| [misuse-two-files](misuse-two-files.kav) | misuse | failure | kavach svd reads one SVD file; a second file is an argument it doesn't take, so it prints its usage with exit code 2. |
| n/a | recipes | | save the module and use it: a case runs one command |
| n/a | misuse | | a file that isn't SVD: the spec gives no exit code |
