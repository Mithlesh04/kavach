# approve

`approve Cap.method when <condition> by "<role>" [within <duration>]` in an agent makes a call wait for a person when its condition is true. The call runs once someone approves; a rejection, or a request past its deadline (7 days unless `within` says), fails it with `Denied`. Limits are checked first. Spec [8.3](../../../../docs/spec/08-capabilities-and-agents/03-agents.md); answering in code is [std-agents](../../std-agents/README.md).

| Case | Category | Check | About |
|---|---|---|---|
| [basic-condition-false-runs](basic-condition-false-runs.kav) | basic | positive | a call whose condition is false runs at once |
| [forms.cases.toml](forms.cases.toml) | forms | positive, 4 rows | a role, `within` days or hours, a condition on two arguments |
| [inputs.cases.toml](inputs.cases.toml) | inputs | positive, 7 rows | a condition on one argument, two, a field, arithmetic, a method, a chained comparison, `not` |
| [types.cases.toml](types.cases.toml) | types | positive, 11 rows | a condition on an argument of each kind of type: whole numbers, floats, `Decimal`, `BigInt`, `Bool`, `Char`, text, a list, an optional |
| [places-with-a-limit](places-with-a-limit.kav) | places | positive | after `can` and `limit` in an agent |
| [misuse-condition-not-bool](misuse-condition-not-bool.kav) | misuse | negative | a condition that isn't a `Bool` |
| [conformance: approvals-need-a-person](../../../conformance/08-capabilities/README.md) | fails | conformance | a call whose condition is true, with no one to ask, is refused with `Denied`: already a conformance test |
| [mix-two-approve-lines](mix-two-approve-lines.kav) | mix | positive | two `approve` lines on one method; with no one to ask, the first whose condition holds refuses the call |
| [mix-two-roles-take-two-answers](mix-two-roles-take-two-answers.kav) | mix | positive | under `kavach test`, a call needing two roles takes two scripted answers; the director's no refuses it |
| [mix-limit-refuses-before-asking](mix-limit-refuses-before-asking.kav) | mix | positive | under `kavach test`, a call a limit refuses takes no scripted approval |
| [mix-requests-from-tasks](mix-requests-from-tasks.kav) | mix | positive | under `kavach test`, two tasks' requests each take one scripted yes |
| [places-call-in-a-nested-function](places-call-in-a-nested-function.kav) | places | positive | under `kavach test`, a call three functions below the handler waits for approval and is refused |
| [fails-refused-passed-on-ends-main](fails-refused-passed-on-ends-main.kav) | fails | failure | a refusal passed on with `try` ends `main` with exit code 1 |
| [edges.cases.toml](edges.cases.toml) | edges | positive, 6 rows | at the threshold, one past it, `>=`, zero, a negative amount, a condition always true |
| [recipes-refund-desk](recipes-refund-desk.kav) | recipes | positive | small refunds paid at once, large ones refused for want of finance and counted |
| n/a | layout | | made by the tool from the cases above; an `approve` rule is one line, and `when` and `by` are keywords only inside it (1.6) |
| n/a | nest | | `approve` is a line of an agent's body only (8.3): it holds no statement, and nothing but an agent holds it |
| n/a | chain | | `approve` is a rule, not an expression: it gives no value; the call it guards gives the method's value, as in every case above |
| n/a | stages | | an approval is asked for while running, at every stage; what `kavach test` does with approvals (tries each as approved, rejected and timed out, 11.6) is [agent's stages case](../agent/stages-test-tries-a-refused-approval.kav) |

Already in the conformance tests: an approval with no one to ask is refused, conditions are typed like code ([tests/conformance/08-capabilities](../../../conformance/08-capabilities/README.md)); a test's `approvals:` answered in order, run out, and left over ([tests/conformance/11-testing](../../../conformance/11-testing/README.md)).
