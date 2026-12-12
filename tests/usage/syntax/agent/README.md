# agent

`agent Name { model …  settings …  can …  limit …  approve …  on event(…) { … } }` declares a long-running unit that reacts to events and acts through capabilities under guardrails. `Name.start(Cap: impl, …)` gives a running agent; each `on` handler is a method on it, and every send can fail with an `Error`. Spec [8.3](../../../../docs/spec/08-capabilities-and-agents/03-agents.md), [8.5](../../../../docs/spec/08-capabilities-and-agents/05-agent-modes.md), [8.8](../../../../docs/spec/08-capabilities-and-agents/08-running-an-agent.md).

| Case | Category | Check | About |
|---|---|---|---|
| [basic-start-and-send](basic-start-and-send.kav) | basic | positive | start an agent and send it one event |
| [forms-model-and-settings.cases.toml](forms-model-and-settings.cases.toml) | forms | positive, 6 rows | `model` and `settings` written there, from a `const`, a list of models |
| [forms-shared-by-functions](forms-shared-by-functions.kav) | forms | positive | two agents share a model and settings through functions, one changed with `with` |
| [inputs.cases.toml](inputs.cases.toml) | inputs | positive, 9 rows | a handler's arguments as literals, consts, a `let`, expressions, calls, named, named in reverse, fields, list items |
| [types.cases.toml](types.cases.toml) | types | positive, values.toml rows | a handler that takes and gives each built-in type |
| [types-shapes.cases.toml](types-shapes.cases.toml) | types | positive, 10 rows | a record, a union, a list, a dict, a set, a tuple, an optional, a list of records; a record given back |
| [types-results.cases.toml](types-results.cases.toml) | types | positive, 4 rows | a handler that gives nothing, can fail with its own error or with an `Error` |
| [nest.cases.toml](nest.cases.toml) | nest | positive, 8 rows | a send inside another send's argument, a template, arithmetic, a lambda, an `if`, a `match`, a loop, a `catch` handler |
| [chain.cases.toml](chain.cases.toml) | chain | positive, 5 rows | a send's value feeds a field, a method, `len`, `map` and `join` |
| [places-sends-from-tasks](places-sends-from-tasks.kav) | places | positive | two tasks send to one agent |
| [places-passed-to-a-function](places-passed-to-a-function.kav) | places | positive | a running agent passed to a function |
| [mix-handler-gives-a-record](mix-handler-gives-a-record.kav) | mix | positive | a handler gives a record |
| [edges.cases.toml](edges.cases.toml) | edges | positive, 7 rows | no parameters, never sent, three handlers, the largest `Int`, empty values, Unicode text, a thousand sends |
| [recipes-order-desk](recipes-order-desk.kav) | recipes | positive | an order desk prices lines and refuses empty ones |
| n/a | layout | | made by the tool from the cases above; `model`, `settings`, `can`, `limit`, `approve` and `on` start their own lines (1.6), which every case keeps |
| [fails-audit-signing-key-not-set](fails-audit-signing-key-not-set.kav) | fails | failure | an audit log signed with a key whose variable is not set stops the program at the agent's start (8.6) |
| [stages-test-tries-a-refused-approval](stages-test-tries-a-refused-approval.kav) | stages | failure, known bug | `kavach test` tries each approval as refused, so a handler that panics then fails the test (11.6) |
| [misuse-start-with-a-wrong-implementation](misuse-start-with-a-wrong-implementation.kav) | misuse | negative | `start` given a value that doesn't implement the capability |

Already in the conformance tests: `start` needs each implementation, a handler's panic fails only its send, settings changed with `with`, models chosen in code ([tests/conformance/08-capabilities](../../../conformance/08-capabilities/README.md)).
