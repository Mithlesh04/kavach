# std.ai.Anthropic.read

`p.read(call: AskCall, reply: HttpReply) -> Reply`: what came back, an answer or why there is none; `Anthropic()` reads a 401 as a bad key. Spec [8.4](../../../../docs/spec/08-capabilities-and-agents/04-typed-ai-calls.md).

Experimental (spec [12.8](../../../../docs/spec/12-maintainability.md#128-stable-and-experimental-features)): it has `basic` cases only. The other categories wait until models and providers are stable.

| Case | Category | Check | About |
|---|---|---|---|
| [basic-a-bad-key](basic-a-bad-key.kav) | basic | positive | a 401 read as a bad key |
| n/a | forms, layout, inputs, types, nest, chain, places, mix, edges, misuse, fails, recipes, stages | | models and providers (`std.ai`) are experimental (spec 12.8): basic cases only until they are stable |
