# std.ai.Anthropic.read_count

`p.read_count(call: AskCall, reply: HttpReply) -> Int?`: the count in a counting call's reply; `none` when the reply has none. `Anthropic()` reads `input_tokens`. Spec [8.4](../../../../docs/spec/08-capabilities-and-agents/04-typed-ai-calls.md).

Experimental (spec [12.8](../../../../docs/spec/12-maintainability.md#128-stable-and-experimental-features)): it has `basic` cases only. The other categories wait until models and providers are stable.

| Case | Category | Check | About |
|---|---|---|---|
| [basic-input-tokens](basic-input-tokens.kav) | basic | positive | the count in a reply |
| n/a | forms, layout, inputs, types, nest, chain, places, mix, edges, misuse, fails, recipes, stages | | models and providers (`std.ai`) are experimental (spec 12.8): basic cases only until they are stable |
