# std.agents.waiting

`agents.waiting() -> [ApprovalRequest]` gives the approval requests that wait in the project's agents folder, oldest first. Each has `id`, `agent_name`, `call`, `by`, `why`, `asked` and `until`, all `String`. It needs `Approvals`. Under `kavach test` and in a dry run it is empty. Spec [14.16](../../../../docs/spec/14-standard-library/16-agents.md).

| Case | Category | Check | About |
|---|---|---|---|
| [basic-nothing-waits-under-test](basic-nothing-waits-under-test.kav) | basic | positive | empty under test, mapped to ids |
| n/a | forms, layout, types, places, mix, fails, recipes, stages | | `std.agents` is experimental (spec 12.8): basic cases only until it is stable; the other cases here were written before that rule |
| n/a | inputs | | it takes no arguments |
| [edges-nothing-waits-in-a-new-project](edges-nothing-waits-in-a-new-project.kav) | edges | positive | a project whose agents never asked: an empty list |
| n/a | nest | | a request that really waits is read in [answer's basic case](../answer/basic-approve-a-waiting-request.kav) |
| [chain-filter-by-role](chain-filter-by-role.kav) | chain | positive | filtered by `by`, counted |
| [misuse-needs-approvals](misuse-needs-approvals.kav) | misuse | negative | a function without `Approvals` |
