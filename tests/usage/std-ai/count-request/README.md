# std.ai.Anthropic.count_request

`p.count_request(call: AskCall) -> HttpCall?`: the request that counts a call's input tokens; `none` when the provider has no counting call. `Anthropic()`'s goes to `/v1/messages/count_tokens`. Spec [8.4](../../../../docs/spec/08-capabilities-and-agents/04-typed-ai-calls.md).

Experimental (spec [12.8](../../../../docs/spec/12-maintainability.md#128-stable-and-experimental-features)): it has `basic` cases only. The other categories wait until models and providers are stable.

| Case | Category | Check | About |
|---|---|---|---|
| [basic-the-counting-address](basic-the-counting-address.kav) | basic | positive | the address of the counting call |
| n/a | forms, layout, inputs, types, nest, chain, places, mix, edges, misuse, fails, recipes, stages | | models and providers (`std.ai`) are experimental (spec 12.8): basic cases only until they are stable |
