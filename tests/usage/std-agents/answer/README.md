# std.agents.answer

`agents.answer(id, approved: Bool, by: String, reason: String? = none) ! ApprovalError` answers the approval request `id`, as `kavach approve` and `kavach deny` do; `by` goes to the audit log. It needs `Approvals`, which an agent's `can` may never list. It fails with `NotWaiting(id)` when no such request waits, and `Failed(id, reason)` when the answer can't be written. Spec [14.16](../../../../docs/spec/14-standard-library/16-agents.md).

| Case | Category | Check | About |
|---|---|---|---|
| n/a | basic, nest, chain, edges | | an answer that succeeds needs a request waiting from another program in the same project; a case is one program |
| n/a | forms, layout, types, places, mix, recipes, stages | | `std.agents` is experimental (spec 12.8): basic cases only until it is stable; the other cases here were written before that rule |
| [inputs-with-a-reason](inputs-with-a-reason.kav) | inputs | positive | `approved: false` with a `reason` |
| [misuse-approved-is-a-bool](misuse-approved-is-a-bool.kav) | misuse | negative | `approved: "yes"` |
| [conformance: agents-tests-have-no-waiting-approvals](../../../conformance/14-standard-library/README.md) | fails | conformance | `NotWaiting` matched with its id under test, already a conformance test |

Already in the conformance tests: answering needs `Approvals`, an agent can't list it, answering a request that doesn't wait ([tests/conformance/14-standard-library](../../../conformance/14-standard-library/README.md)).
