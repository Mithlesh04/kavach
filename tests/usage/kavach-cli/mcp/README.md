# kavach-cli/mcp

`kavach mcp`: a Model Context Protocol server for AI assistants, on standard input and output, run on the machine itself ([13.8](../../../../docs/spec/13-ai-tooling.md#138-one-guide-and-one-server-for-every-ai-tool), [10.5](../../../../docs/spec/10-modules-and-packages/05-command-line.md)). A case runs one command and checks its output and exit code, so the cases here cover the command line only.

| Case | Category | Check | About |
|---|---|---|---|
| [basic-help](basic-help.kav) | basic | positive | kavach mcp --help prints the usage of the MCP server command, and ends with exit code 0. |
| [misuse-unknown-option](misuse-unknown-option.kav) | misuse | failure | kavach mcp serves on standard input and output, so it takes no --port: it prints its usage with exit code 2. |
| n/a | basic | | The tools it serves and their answers: they are messages of the protocol, whose form the spec leaves to MCP |
| n/a | fails | | A `run` or `test` stopped after 30 seconds with exit code 124: it is said in a protocol answer |
| [forms.cases.toml](forms.cases.toml) | forms | positive, 3 rows | `-h`, and `kv mcp` with `--help` and `-h` |
| n/a | inputs, edges, chain, mix, recipes | | the server takes no arguments; what it reads and answers are protocol messages on standard input and output, whose form the spec leaves to MCP (13.8) |
| n/a | layout, types, nest, places | | a command line, not code: the shell splits its words, so it has no layout; it takes words, not typed values; it can't sit inside an expression; it runs from a shell, not from a place in code |
| n/a | stages | | `kavach mcp` is no stage: a case with `Command:` runs it instead of the stages (format.md) |
