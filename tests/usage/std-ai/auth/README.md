# std.ai.Anthropic.auth

`p.auth(model: Model) -> Auth`: where the key goes in a request, which the runtime reads and fills in; `Anthropic()` puts it in the header `x-api-key`. Spec [8.4](../../../../docs/spec/08-capabilities-and-agents/04-typed-ai-calls.md).

Experimental (spec [12.8](../../../../docs/spec/12-maintainability.md#128-stable-and-experimental-features)): it has `basic` cases only. The other categories wait until models and providers are stable.

| Case | Category | Check | About |
|---|---|---|---|
| [basic-the-key-goes-in-a-header](basic-the-key-goes-in-a-header.kav) | basic | positive | the header the key goes in |
| n/a | forms, layout, inputs, types, nest, chain, places, mix, edges, misuse, fails, recipes, stages | | models and providers (`std.ai`) are experimental (spec 12.8): basic cases only until they are stable |
