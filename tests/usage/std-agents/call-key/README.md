# std.agents.call_key

`agents.call_key() -> String?` gives, inside a capability's implementation called from a durable agent's handler, the key of the running call (`RefundBot-7-2`), the same in the run after a crash; `none` anywhere else. It needs no capability. Spec [14.16](../../../../docs/spec/14-standard-library/16-agents.md).

| Case | Category | Check | About |
|---|---|---|---|
| [conformance: call-key-is-none-outside-a-call](../../../conformance/14-standard-library/README.md) | basic | conformance | `none` outside a call, already a conformance test |
| n/a | forms, layout, types, places, mix, fails, recipes, stages | | `std.agents` is experimental (spec 12.8): basic cases only until it is stable; the other cases here were written before that rule |
| n/a | inputs | | it takes no arguments |
| [nest-in-text-with-a-default](nest-in-text-with-a-default.kav) | nest | positive | `?? "…"` inside a template |
| [conformance: agents-call-key-is-none-without-a-journal](../../../conformance/14-standard-library/README.md) | chain | conformance | an implementation's own key when there is none, already a conformance test |
| [edges-two-calls-two-events](edges-two-calls-two-events.kav) | edges | positive | each call's key starts with the agent's name; two calls of an event share its number, another event has another (where numbers start is left open) |
| [misuse-optional-as-text](misuse-optional-as-text.kav) | misuse | negative | a `String?` kept in a `String` |
