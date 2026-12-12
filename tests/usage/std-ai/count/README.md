# std.ai.count

`ai.count(prompt, model: m) -> Count ! AiError`: a prompt's input tokens, counted before it is sent, with the provider's counting call, or else its estimate made without the network. It needs `Ai`. Spec [8.4](../../../../docs/spec/08-capabilities-and-agents/04-typed-ai-calls.md).

Experimental (spec [12.8](../../../../docs/spec/12-maintainability.md#128-stable-and-experimental-features)): it has `basic` cases only. The other categories wait until models and providers are stable.

| Case | Category | Check | About |
|---|---|---|---|
| [basic-an-estimate](basic-an-estimate.kav) | basic | positive | an estimate when the provider has no counting call |
| [basic-nothing-counted-in-a-test](basic-nothing-counted-in-a-test.kav) | basic | positive | a `test` block without `with Ai = real`: 0 tokens, a dry run |
| n/a | forms, layout, inputs, types, nest, chain, places, mix, edges, misuse, fails, recipes, stages | | models and providers (`std.ai`) are experimental (spec 12.8): basic cases only until they are stable |
