# std.ai.spent

`ai.spent(by: String = …) -> Spent`: what every `ask` of the run took so far, or one agent's with `by:`. It needs no capability. Spec [8.4](../../../../docs/spec/08-capabilities-and-agents/04-typed-ai-calls.md).

Experimental (spec [12.8](../../../../docs/spec/12-maintainability.md#128-stable-and-experimental-features)): it has `basic` cases only. The other categories wait until models and providers are stable.

| Case | Category | Check | About |
|---|---|---|---|
| [basic-no-asks-yet](basic-no-asks-yet.kav) | basic | positive | nothing spent before any ask |
| [basic-scripted-asks-add-nothing](basic-scripted-asks-add-nothing.kav) | basic | positive | asks a test scripts reach no model, so they add nothing |
| n/a | forms, layout, inputs, types, nest, chain, places, mix, edges, misuse, fails, recipes, stages | | models and providers (`std.ai`) are experimental (spec 12.8): basic cases only until they are stable |
