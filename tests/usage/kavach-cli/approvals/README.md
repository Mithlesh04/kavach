# kavach-cli/approvals

`kavach approvals`, `kavach approve` and `kavach deny`: the requests a project's agents wait on, and answering them ([10.5](../../../../docs/spec/10-modules-and-packages/05-command-line.md), [8.3](../../../../docs/spec/08-capabilities-and-agents/03-agents.md)). Agents are experimental (12.8), so they get `basic` cases only.

| Case | Category | Check | About |
|---|---|---|---|
| [basic-no-requests](basic-no-requests.kav) | basic | positive | kavach approvals in a project whose agents wait on nothing lists no request and ends with exit code 0. |
| n/a | basic | | `kavach approve` and `kavach deny`: a request to answer needs an agent waiting while the command runs |
