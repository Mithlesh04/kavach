# std.ai.count

`ai.count(prompt, model: m) -> Count ! AiError`: a prompt's input tokens, counted before it is sent, with the provider's counting call, or else its estimate made without the network. It needs `Ai`. Spec [8.4](../../../../docs/spec/08-capabilities-and-agents/04-typed-ai-calls.md).

| Case | Category | Check | About |
|---|---|---|---|
| [basic-an-estimate](basic-an-estimate.kav) | basic | positive | an estimate when the provider has no counting call |
| [basic-nothing-counted-in-a-test](basic-nothing-counted-in-a-test.kav) | basic | positive | a `test` block without `with Ai = real`: 0 tokens, a dry run |
| [forms-asks-in-a-test.cases.toml](../forms-asks-in-a-test.cases.toml) | forms | positive, 1 row | other ways to write it, in a test |
| [inputs-in-a-test.cases.toml](../inputs-in-a-test.cases.toml) | inputs | positive, 1 row | arguments from variables and expressions, in a test |
| [types-in-a-test.cases.toml](../types-in-a-test.cases.toml) | types | positive, 1 row | the types it gives, in a test |
| [nest-in-a-test.cases.toml](../nest-in-a-test.cases.toml) | nest | positive, 1 row | inside another expression, in a test |
| [chain-in-a-test.cases.toml](../chain-in-a-test.cases.toml) | chain | positive, 1 row | its result feeds the next call, in a test |
| [places-in-a-test.cases.toml](../places-in-a-test.cases.toml) | places | positive, 1 row | in a function and a loop, in a test |
| [mix-in-a-test.cases.toml](../mix-in-a-test.cases.toml) | mix | positive, 1 row | with `catch`, `match` and `if`, in a test |
| [edges-in-a-test.cases.toml](../edges-in-a-test.cases.toml) | edges | positive, 1 row | an empty prompt, a `Bool` answer |
| [misuse-needs-ai.cases.toml](../misuse-needs-ai.cases.toml) | misuse | negative, 1 row | called where `Ai` isn't listed |
| [fails-no-counting-call-and-no-estimate](fails-no-counting-call-and-no-estimate.kav) | fails | failure | `ai.count` with a provider that has neither a counting call nor an estimate fails with `Failed(status: 0, …)`; main passes it on, so the program exits with 1, and no network is reached |
| [stages-an-estimate-when-run-nothing-in-a-test](stages-an-estimate-when-run-nothing-in-a-test.kav) | stages | positive | the same `ai.count` gives the provider's estimate when the program runs, and counts nothing in a test, which calls no provider method |
| [recipes-ask-only-when-it-fits](recipes-ask-only-when-it-fits.kav) | recipes | positive | a program counts a prompt before it asks, and asks only when it fits; in a test the count is 0 and the scripted answer comes back |
| n/a | layout | | made by the tool from the other cases (format.md): no line break changes what a call means |
