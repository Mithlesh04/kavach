# kavach-cli/update

`kavach update`: fetch every git dependency again and rewrite `kavach.lock` ([10.5](../../../../docs/spec/10-modules-and-packages/05-command-line.md), [10.12](../../../../docs/spec/10-modules-and-packages/12-dependencies.md)). Cases have no git dependency, so nothing is fetched.

| Case | Category | Check | About |
|---|---|---|---|
| [basic-path-dependencies-only](basic-path-dependencies-only.kav) | basic | positive | kavach update in a project whose only dependency is a folder has no git dependency to fetch, and ends with exit code 0. |
| [edges-no-dependencies](edges-no-dependencies.kav) | edges | positive | kavach update in a project with no dependencies has nothing to fetch, and ends with exit code 0. |
| [misuse-dependency-name](misuse-dependency-name.kav) | misuse | failure | kavach update fetches every git dependency and takes no name, so a name is an argument it doesn't take: exit code 2. |
| n/a | basic | | a git dependency fetched again: it needs the network |
