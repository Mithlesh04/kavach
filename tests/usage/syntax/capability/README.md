# capability

`capability Name { fn method(…) -> T ! E }` names an outside system the code depends on. An ordinary type implements it like an interface; a call goes to the implementation the running agent was started with, or the one a test provides, and fails with `Denied` anywhere else. Every method's error type has `Denied(reason: String)`. Spec [8.2](../../../../docs/spec/08-capabilities-and-agents/02-declaring-capabilities.md).

| Case | Category | Check | About |
|---|---|---|---|
| [basic-declare-implement-call](basic-declare-implement-call.kav) | basic | positive | declare, implement, start an agent with it, call |
| [forms.cases.toml](forms.cases.toml) | forms | positive, 2 rows | granted whole or per method |
| [places-task-in-handler](places-task-in-handler.kav) | places | positive | called from a task the handler spawned |
| [mix-test-gives-the-implementation](mix-test-gives-the-implementation.kav) | mix | positive | a `test` block gives the implementation with `with` |
| [misuse-implementation-misses-a-method](misuse-implementation-misses-a-method.kav) | misuse | negative | an implementation without one of the methods |
| [stages-generated-answer-breaks-ensure](stages-generated-answer-breaks-ensure.kav) | stages | failure | kavach test fakes a declared capability: each call gives a generated success value, so a Quote with a price of -1 is tried, and an ensure that trusts the price fails there. |

Already in the conformance tests: the error type needs `Denied`, a call outside an agent is `Denied` ([tests/conformance/08-capabilities](../../../conformance/08-capabilities/README.md)).
