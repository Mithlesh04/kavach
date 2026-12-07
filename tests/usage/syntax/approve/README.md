# approve

`approve Cap.method when <condition> by "<role>" [within <duration>]` in an agent makes a call wait for a person when its condition is true. The call runs once someone approves; a rejection, or a request past its deadline (7 days unless `within` says), fails it with `Denied`. Limits are checked first. Spec [8.3](../../../../docs/spec/08-capabilities-and-agents/03-agents.md); answering in code is [std-agents](../../std-agents/README.md).

| Case | Category | Check | About |
|---|---|---|---|
| [basic-condition-false-runs](basic-condition-false-runs.kav) | basic | positive | a call whose condition is false runs at once |
| [forms.cases.toml](forms.cases.toml) | forms | positive, 4 rows | a role, `within` days or hours, a condition on two arguments |
| [places-with-a-limit](places-with-a-limit.kav) | places | positive | after `can` and `limit` in an agent |
| [misuse-condition-not-bool](misuse-condition-not-bool.kav) | misuse | negative | a condition that isn't a `Bool` |
| [conformance: approvals-need-a-person](../../../conformance/08-capabilities/README.md) | fails | conformance | a call whose condition is true, with no one to ask, is refused with `Denied`: already a conformance test, though 8.3 doesn't say it yet (an open question) |
| n/a | mix | | two `approve` lines for one method: the spec doesn't say whether both may be written, or who is asked when both conditions hold (an open question) |

Already in the conformance tests: an approval with no one to ask is refused, conditions are typed like code ([tests/conformance/08-capabilities](../../../conformance/08-capabilities/README.md)).
