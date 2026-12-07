# agent

`agent Name { model …  settings …  can …  limit …  approve …  on event(…) { … } }` declares a long-running unit that reacts to events and acts through capabilities under guardrails. `Name.start(Cap: impl, …)` gives a running agent; each `on` handler is a method on it, and every send can fail with an `Error`. Spec [8.3](../../../../docs/spec/08-capabilities-and-agents/03-agents.md), [8.5](../../../../docs/spec/08-capabilities-and-agents/05-agent-modes.md), [8.8](../../../../docs/spec/08-capabilities-and-agents/08-running-an-agent.md).

| Case | Category | Check | About |
|---|---|---|---|
| [basic-start-and-send](basic-start-and-send.kav) | basic | positive | start an agent and send it one event |
| [forms-model-and-settings.cases.toml](forms-model-and-settings.cases.toml) | forms | positive, 6 rows | `model` and `settings` written there, from a `const`, a list of models |
| [forms-shared-by-functions](forms-shared-by-functions.kav) | forms | positive | two agents share a model and settings through functions, one changed with `with` |
| [places-sends-from-tasks](places-sends-from-tasks.kav) | places | positive | two tasks send to one agent |
| [places-passed-to-a-function](places-passed-to-a-function.kav) | places | positive | a running agent passed to a function |
| [mix-handler-gives-a-record](mix-handler-gives-a-record.kav) | mix | positive | a handler gives a record |
| [misuse-start-with-a-wrong-implementation](misuse-start-with-a-wrong-implementation.kav) | misuse | negative | `start` given a value that doesn't implement the capability |

Already in the conformance tests: `start` needs each implementation, a handler's panic fails only its send, settings changed with `with`, models chosen in code ([tests/conformance/08-capabilities](../../../conformance/08-capabilities/README.md)).
