# kavach-cli/proto

`kavach proto <file>`: print the `proto3` file for a program's record and union types ([10.5](../../../../docs/spec/10-modules-and-packages/05-command-line.md), [14.14](../../../../docs/spec/14-standard-library/14-grpc.md)). The spec gives the conventions (field numbers, types) but not the printed file's layout, so cases check the exit code.

| Case | Category | Check | About |
|---|---|---|---|
| [basic-records](basic-records.kav) | basic | positive | kavach proto file prints the proto3 file for the program's record types, and ends with exit code 0. |
| [inputs-union-list-and-optional](inputs-union-list-and-optional.kav) | inputs | positive | kavach proto takes a file whose record holds a union, a list and an optional field. |
| [edges-generic-type](edges-generic-type.kav) | edges | positive | A generic type has no one message, so kavach proto skips it with a comment and still ends with exit code 0. |
| [misuse-unknown-option](misuse-unknown-option.kav) | misuse | failure | kavach proto prints the file to standard output and has no --out, so it prints its usage with exit code 2. |
| n/a | inputs | | `kavach proto` with no file in a project: 10.5 doesn't list it among the commands that work on the project |
| [forms-kv-alias](forms-kv-alias.kav) | forms | positive | kv is a short alias for kavach, so kv proto prints the same proto3 file and ends with exit code 0. |
| n/a | fails | | a file that doesn't compile, or one with no type to write: the spec gives no exit code for either |
| n/a | chain, mix, recipes | | the `.proto` text goes to standard output, which no later command reads, and a case can't save it to a file for another tool |
| n/a | layout, types, nest, places | | a command line, not code: the shell splits its words, so it has no layout; it takes words, not typed values; it can't sit inside an expression; it runs from a shell, not from a place in code |
| n/a | stages | | `kavach proto` is no stage: a case with `Command:` runs it instead of the stages (format.md) |
