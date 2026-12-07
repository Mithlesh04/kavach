# ask

`ask<T>(prompt, model: m)` sends a prompt to an AI model and gives a checked value of `T`, or fails with an `AiError`. It needs `Ai`. These cases never reach a real model: they are compile errors. Spec [8.4](../../../../docs/spec/08-capabilities-and-agents/04-typed-ai-calls.md).

| Case | Category | Check | About |
|---|---|---|---|
| [misuse-needs-ai](misuse-needs-ai.kav) | misuse | negative | a function without `Ai` |
| [misuse-missing-try](misuse-missing-try.kav) | misuse | negative | the result taken without `try` |
| [misuse-secret-in-prompt](misuse-secret-in-prompt.kav) | misuse | negative | a secret in the prompt |
| n/a | basic | | a positive case must get an answer without a real model. The spec doesn't say whether a `test` block given `uses Ai` gets the generated answers of 11.5 or reaches the provider (8.4 moves its calls with `KAVACH_AI_URL`, so it seems to reach it): an open question |

Already in the conformance tests: `AiError`'s variants, a `Model` with `temperature`, model lists, prices and counts, dicts and tuples on the wire ([tests/conformance/08-capabilities](../../../conformance/08-capabilities/README.md)). Not written: fallbacks, retries and costs, which need a fake provider server; the format has no way to start one.
