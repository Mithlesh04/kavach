# capability

`capability Name { fn method(…) -> T ! E }` names an outside system the code depends on. An ordinary type implements it like an interface; a call goes to the implementation the running agent was started with, or the one a test provides, and fails with `Denied` anywhere else. Every method's error type has `Denied(reason: String)`. Spec [8.2](../../../../docs/spec/08-capabilities-and-agents/02-declaring-capabilities.md).

| Case | Category | Check | About |
|---|---|---|---|
| [basic-declare-implement-call](basic-declare-implement-call.kav) | basic | positive | declare, implement, start an agent with it, call |
| [forms.cases.toml](forms.cases.toml) | forms | positive, 2 rows | granted whole or per method |
| [inputs.cases.toml](inputs.cases.toml) | inputs | positive, 6 rows | a call's arguments as parameters, literals, expressions, named, named in reverse, a `const` and a call |
| [types.cases.toml](types.cases.toml) | types | positive, values.toml rows | a method that takes and gives each built-in type |
| [nest.cases.toml](nest.cases.toml) | nest | positive, 8 rows | a call in a template, another call's argument, arithmetic, a loop, a lambda, another call's `catch`, an `if`, a `match` on its result |
| [chain.cases.toml](chain.cases.toml) | chain | positive, 4 rows | a call's record feeds a field and `upper`, an item, `map` and `sum`, `len` |
| [places-task-in-handler](places-task-in-handler.kav) | places | positive | called from a task the handler spawned |
| [mix-test-gives-the-implementation](mix-test-gives-the-implementation.kav) | mix | positive | a `test` block gives the implementation with `with` |
| [edges.cases.toml](edges.cases.toml) | edges | positive, 4 rows | a method with no arguments, one that gives nothing, three methods, a fixed answer |
| [misuse-implementation-misses-a-method](misuse-implementation-misses-a-method.kav) | misuse | negative | an implementation without one of the methods |
| [fails-no-implementation-outside-an-agent](fails-no-implementation-outside-an-agent.kav) | fails | failure | outside an agent and a test, a call fails with `Denied("no implementation of …")` |
| [recipes-notifier-collects-messages](recipes-notifier-collects-messages.kav) | recipes | positive | a shipper tells each customer through a declared capability |
| n/a | layout | | made by the tool from the cases above; no line break changes a capability's meaning (1.1) |
| [stages-generated-answer-breaks-ensure](stages-generated-answer-breaks-ensure.kav) | stages | failure | kavach test fakes a declared capability: each call gives a generated success value, so a Quote with a price of -1 is tried, and an ensure that trusts the price fails there. |

Already in the conformance tests: the error type needs `Denied`, a call outside an agent is `Denied` ([tests/conformance/08-capabilities](../../../conformance/08-capabilities/README.md)).
