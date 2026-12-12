# std.ai.Anthropic.key_variable

`p.key_variable() -> String`: the variable holding the key when the `Model` names none; `Anthropic()`'s is `ANTHROPIC_API_KEY`. Spec [8.4](../../../../docs/spec/08-capabilities-and-agents/04-typed-ai-calls.md).

Experimental (spec [12.8](../../../../docs/spec/12-maintainability.md#128-stable-and-experimental-features)): it has `basic` cases only. The other categories wait until models and providers are stable.

| Case | Category | Check | About |
|---|---|---|---|
| [basic-anthropic-names-its-variable](basic-anthropic-names-its-variable.kav) | basic | positive | the variable Anthropic reads its key from |
| n/a | forms, layout, inputs, types, nest, chain, places, mix, edges, misuse, fails, recipes, stages | | models and providers (`std.ai`) are experimental (spec 12.8): basic cases only until they are stable |
