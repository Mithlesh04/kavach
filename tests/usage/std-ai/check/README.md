# std.ai.Anthropic.check

`p.check(model: Model) -> [String]`: the settings of `model` this provider can't take, each with why; run when the program is built, on each `Model` it writes. Spec [8.4](../../../../docs/spec/08-capabilities-and-agents/04-typed-ai-calls.md).

Experimental (spec [12.8](../../../../docs/spec/12-maintainability.md#128-stable-and-experimental-features)): it has `basic` cases only. The other categories wait until models and providers are stable.

| Case | Category | Check | About |
|---|---|---|---|
| [basic-a-model-it-takes](basic-a-model-it-takes.kav) | basic | positive | nothing to refuse in a plain model |
| n/a | forms, layout, inputs, types, nest, chain, places, mix, edges, misuse, fails, recipes, stages | | models and providers (`std.ai`) are experimental (spec 12.8): basic cases only until they are stable |
