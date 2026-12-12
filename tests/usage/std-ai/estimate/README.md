# std.ai.Anthropic.estimate

`p.estimate(call: AskCall) -> Estimate?`: a count made without the network; `Anthropic()`'s is one token for every 4 characters of the prompt and `instructions`, rounded up. Spec [8.4](../../../../docs/spec/08-capabilities-and-agents/04-typed-ai-calls.md).

Experimental (spec [12.8](../../../../docs/spec/12-maintainability.md#128-stable-and-experimental-features)): it has `basic` cases only. The other categories wait until models and providers are stable.

| Case | Category | Check | About |
|---|---|---|---|
| [basic-eight-characters](basic-eight-characters.kav) | basic | positive | two tokens for eight characters |
| n/a | forms, layout, inputs, types, nest, chain, places, mix, edges, misuse, fails, recipes, stages | | models and providers (`std.ai`) are experimental (spec 12.8): basic cases only until they are stable |
