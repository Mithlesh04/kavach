# kavach-cli/approvals

`kavach approvals`, `kavach approve` and `kavach deny`: the requests a project's agents wait on, and answering them ([10.5](../../../../docs/spec/10-modules-and-packages/05-command-line.md), [8.3](../../../../docs/spec/08-capabilities-and-agents/03-agents.md)). Agents are experimental (12.8), so they get `basic` cases only, and the command lines `kavach` refuses before it looks at any request.

| Case | Category | Check | About |
|---|---|---|---|
| [basic-no-requests](basic-no-requests.kav) | basic | positive | kavach approvals in a project whose agents wait on nothing lists no request and ends with exit code 0. |
| [misuse-unknown-option](misuse-unknown-option.kav) | misuse | failure | kavach approvals takes no options; --all is an argument it doesn't take, so it prints its usage with exit code 2. |
| [misuse-answer-options.cases.toml](misuse-answer-options.cases.toml) | misuse | failure, 5 rows | `approve` or `deny` without `--as`, `--reason` on `approve`, `--as` or `--reason` with nothing after it: refused before any request is looked for |
| n/a | basic | | `kavach approve` and `kavach deny`: a request to answer needs an agent waiting while the command runs |
| [forms-kv-alias](forms-kv-alias.kav) | forms | positive | kv is a short alias for kavach, so kv approvals lists the requests waiting the same way and ends with exit code 0. |
| n/a | inputs, edges, chain, mix, recipes | | every other use needs a request waiting: an agent paused on an `approve` line while the command runs (8.3), and a case runs its commands one after another, never beside a program |
| n/a | fails | | `kavach approve` or `deny` of a request that isn't waiting: 14.16 gives `NotWaiting` in code, but 10.5 gives the command no exit code |
| n/a | layout, types, nest, places | | a command line, not code: the shell splits its words, so it has no layout; it takes words, not typed values; it can't sit inside an expression; it runs from a shell, not from a place in code |
| n/a | stages | | `kavach approvals` is no stage: a case with `Command:` runs it instead of the stages (format.md) |
