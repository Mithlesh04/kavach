# kavach-cli/update

`kavach update`: fetch every git dependency again and rewrite `kavach.lock` ([10.5](../../../../docs/spec/10-modules-and-packages/05-command-line.md), [10.12](../../../../docs/spec/10-modules-and-packages/12-dependencies.md)). Cases have no git dependency, so nothing is fetched.

| Case | Category | Check | About |
|---|---|---|---|
| [basic-path-dependencies-only](basic-path-dependencies-only.kav) | basic | positive | kavach update in a project whose only dependency is a folder has no git dependency to fetch, and ends with exit code 0. |
| [edges-no-dependencies](edges-no-dependencies.kav) | edges | positive | kavach update in a project with no dependencies has nothing to fetch, and ends with exit code 0. |
| [misuse-dependency-name](misuse-dependency-name.kav) | misuse | failure | kavach update fetches every git dependency and takes no name, so a name is an argument it doesn't take: exit code 2. |
| n/a | basic | | a git dependency fetched again: it needs the network |
| [forms-kv-alias](forms-kv-alias.kav) | forms | positive | kv is a short alias for kavach, so kv update in a project with no git dependency has nothing to fetch and ends with exit code 0. |
| [chain-after-add](chain-after-add.kav) | chain | positive | After kavach add of a path dependency, kavach update has no git dependency to fetch again, and ends with exit code 0. |
| n/a | inputs, mix, fails, recipes | | everything `kavach update` does beyond these is fetching git dependencies again, which needs the network |
| n/a | layout, types, nest, places | | a command line, not code: the shell splits its words, so it has no layout; it takes words, not typed values; it can't sit inside an expression; it runs from a shell, not from a place in code |
| n/a | stages | | `kavach update` is no stage: a case with `Command:` runs it instead of the stages (format.md) |
