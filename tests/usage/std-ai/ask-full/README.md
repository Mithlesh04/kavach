# std.ai.ask_full

`ai.ask_full<T>(prompt, model: m) -> Asked<T> ! AiError` asks as `ask<T>` does, with the same models, retries, fallbacks, limits and errors, and gives the answer as `value` with the `usage`, `cost` and `model` it took. Spec [8.4](../../../../docs/spec/08-capabilities-and-agents/04-typed-ai-calls.md).

Experimental (spec [12.8](../../../../docs/spec/12-maintainability.md#128-stable-and-experimental-features)): it has `basic` cases only. The other categories wait until models and providers are stable.

| Case | Category | Check | About |
|---|---|---|---|
| [basic-scripted-answer](basic-scripted-answer.kav) | basic | positive | a test's scripted answer is the `value` |
| n/a | forms, layout, inputs, types, nest, chain, places, mix, edges, misuse, fails, recipes, stages | | models and providers (`std.ai`) are experimental (spec 12.8): basic cases only until they are stable |
