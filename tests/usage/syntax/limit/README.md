# limit

`limit Cap.method { rule… }` in an agent sets hard boundaries on a capability's calls: a rule on each call's arguments (`amount <= 10_000`), a `sum(…)` or `count` in a rolling window (`per minute` to `per month`), `held` for calls under way at once, and in `limit Ai` also `tokens` and `cost`. A call that would break a rule is not run; it fails with `Denied("limit broken: <rule>")`. Spec [8.3](../../../../docs/spec/08-capabilities-and-agents/03-agents.md).

| Case | Category | Check | About |
|---|---|---|---|
| [basic-per-call-rule](basic-per-call-rule.kav) | basic | positive, failure | one call runs, one breaks the rule |
| [forms.cases.toml](forms.cases.toml) | forms | positive, 8 rows | each kind of rule and window, several rules |
| [edges-at-the-limit.cases.toml](edges-at-the-limit.cases.toml) | edges | positive, 4 rows | a call that reaches the limit exactly runs |
| [edges-one-past.cases.toml](edges-one-past.cases.toml) | edges | failure, 3 rows | one past the limit is refused |
| [places-limit-ai](places-limit-ai.kav) | places | positive | `limit Ai` with count, tokens and cost |
| [mix-limit-before-approval](mix-limit-before-approval.kav) | mix | positive, failure | a limit refuses before an approval is asked |
| [misuse-unknown-argument](misuse-unknown-argument.kav) | misuse | negative | a rule names an argument the method doesn't have |
| [inputs.cases.toml](inputs.cases.toml) | inputs | positive, 4 rows | a rule reads a field of the first argument, the second argument, a `sum` of one, the `count` |
| [types.cases.toml](types.cases.toml) | types | positive, 7 rows | a rule on an `Int`, `Int8`, `UInt32`, `Decimal`, `Float` and `BigInt` argument, and a `Decimal` sum |
| [fails-denied-ends-main](fails-denied-ends-main.kav) | fails | failure | a refused call passed on with `try` ends `main` with `Denied` |
| [recipes-refund-bot-caps](recipes-refund-bot-caps.kav) | recipes | positive | a refund bot capped per call and per day |
| n/a | layout | | made by the tool from the cases above; a block holds one rule a line, and no other line break changes a rule's meaning (8.3) |
| n/a | nest | | a `limit` block stands only in an agent's body, one per method (8.3); rules don't nest, and two blocks side by side are [places-limit-ai](places-limit-ai.kav) and [mix-limit-before-approval](mix-limit-before-approval.kav) |
| n/a | chain | | a `limit` is a declaration in an agent, so it gives no value; what a refused call gives is `Denied` |
| n/a | stages | | a limit is checked only while running, step 3 of 8.3's order, the same in `run` and `build`: a call with a known amount past it compiles and is refused while running, as [basic-per-call-rule](basic-per-call-rule.kav) shows; `can` is the part checked when compiling |

Already in the conformance tests: `held` takes no window, `held` counts calls under way, sums and counts count calls that ran, rules are typed like code, `tokens` and `cost` only for `limit Ai` ([tests/conformance/08-capabilities](../../../conformance/08-capabilities/README.md)).
