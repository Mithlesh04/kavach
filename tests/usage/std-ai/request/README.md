# std.ai.Anthropic.request

`p.request(call: AskCall) -> HttpCall`: the request for one `ask`; `Anthropic()`'s posts to `<api_url>/v1/messages`. Spec [8.4](../../../../docs/spec/08-capabilities-and-agents/04-typed-ai-calls.md).

Experimental (spec [12.8](../../../../docs/spec/12-maintainability.md#128-stable-and-experimental-features)): it has `basic` cases only. The other categories wait until models and providers are stable.

| Case | Category | Check | About |
|---|---|---|---|
| [basic-the-messages-address](basic-the-messages-address.kav) | basic | positive | the address of the Messages call |
| n/a | forms, layout, inputs, types, nest, chain, places, mix, edges, misuse, fails, recipes, stages | | models and providers (`std.ai`) are experimental (spec 12.8): basic cases only until they are stable |
