# std.ai.ask_full

`ai.ask_full<T>(prompt, model: m) -> Asked<T> ! AiError` asks as `ask<T>` does, with the same models, retries, fallbacks, limits and errors, and gives the answer as `value` with the `usage`, `cost` and `model` it took. Spec [8.4](../../../../docs/spec/08-capabilities-and-agents/04-typed-ai-calls.md).

| Case | Category | Check | About |
|---|---|---|---|
| [basic-scripted-answer](basic-scripted-answer.kav) | basic | positive | a test's scripted answer is the `value` |
| [forms-asks-in-a-test.cases.toml](../forms-asks-in-a-test.cases.toml) | forms | positive, 1 row | other ways to write it, in a test |
| [inputs-in-a-test.cases.toml](../inputs-in-a-test.cases.toml) | inputs | positive, 1 row | arguments from variables and expressions, in a test |
| [types-in-a-test.cases.toml](../types-in-a-test.cases.toml) | types | positive, 1 row | the types it gives, in a test |
| [nest-in-a-test.cases.toml](../nest-in-a-test.cases.toml) | nest | positive, 1 row | inside another expression, in a test |
| [chain-in-a-test.cases.toml](../chain-in-a-test.cases.toml) | chain | positive, 1 row | its result feeds the next call, in a test |
| [places-in-a-test.cases.toml](../places-in-a-test.cases.toml) | places | positive, 1 row | in a function and a loop, in a test |
| [mix-in-a-test.cases.toml](../mix-in-a-test.cases.toml) | mix | positive, 1 row | with `catch`, `match` and `if`, in a test |
| [edges-in-a-test.cases.toml](../edges-in-a-test.cases.toml) | edges | positive, 1 row | an empty prompt, a `Bool` answer |
| [edges-what-a-test-counts](edges-what-a-test-counts.kav) | edges | positive | in a test: the value and the model's name, no counts, no cost |
| [misuse-needs-ai.cases.toml](../misuse-needs-ai.cases.toml) | misuse | negative, 1 row | called where `Ai` isn't listed |
| [fails-in-a-test.cases.toml](../fails-in-a-test.cases.toml) | fails | failure, 3 rows | a scripted error, answers that run out, an answer of the wrong type: the test fails |
| [recipes-ratings-with-what-they-took](recipes-ratings-with-what-they-took.kav) | recipes | positive | a review tool rates each review with `ask_full` and keeps the value; the test scripts the model's answers |
| n/a | layout | | made by the tool from the other cases (format.md): no line break changes what a call means |
| n/a | stages | | it reaches a model when the program runs, which no case does; in a test it takes the scripted answers (11.8), as the other cases show |
