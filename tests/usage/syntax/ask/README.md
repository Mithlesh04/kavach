# ask

`ask<T>(prompt, model: m)` sends a prompt to an AI model and gives a checked value of `T`, or fails with an `AiError`. It needs `Ai`. These cases never reach a real model: each running case names, with `api_key_env`, a key variable that is never set, so the call fails with `AiError.NoKey` before anything is sent (8.4), and the code handles that. Spec [8.4](../../../../docs/spec/08-capabilities-and-agents/04-typed-ai-calls.md).

| Case | Category | Check | About |
|---|---|---|---|
| [basic-key-not-set](basic-key-not-set.kav) | basic | positive | with no key set, the ask fails with `NoKey` and `catch` gives a default |
| [forms.cases.toml](forms.cases.toml) | forms | positive, 6 rows | the model from a function, written in the call, a module constant, a list, the agent's `model`; `ai.ask_full` |
| [inputs.cases.toml](inputs.cases.toml) | inputs | positive, 7 rows | the prompt as a literal, a template, a `const`, a `let`, a call, joined text, text over lines |
| [types.cases.toml](types.cases.toml) | types | positive, values.toml rows | `ask<T>` for each built-in type with a schema (not `Bytes` or `BigInt`, which have none: 8.4) |
| [types-shapes.cases.toml](types-shapes.cases.toml) | types | positive, 7 rows | a record, a union, a list, a dict, a tuple, an optional, a list of records |
| [types-scripted-answers.cases.toml](types-scripted-answers.cases.toml) | types | positive, values.toml rows | under `kavach test`, a scripted answer of each built-in type with a schema comes back as given (11.8) |
| [types-scripted-shapes.cases.toml](types-scripted-shapes.cases.toml) | types | positive, 16 rows | scripted answers of floats, records (with a default, nested, a sized field, generic), a union with a payload, optionals, lists, dicts, a tuple |
| [types-scripted-json-names.cases.toml](types-scripted-json-names.cases.toml) | types | positive, 2 rows | under `kavach test`, answers whose types have JSON names |
| [nest.cases.toml](nest.cases.toml) | nest | positive, 7 rows | in a template, an argument, a list literal, another ask's handler, an `if` branch, a `match` arm, a loop body |
| [chain.cases.toml](chain.cases.toml) | chain | positive, 5 rows | the value with its `catch` feeds `upper`, `len`, `min`, `map` and `sum`, `split` |
| [places.cases.toml](places.cases.toml) | places | positive, 9 rows | `main`, a function with `uses Ai`, a `pub` one, one that passes the error on, a lambda, a method, a task, an agent handler, a loop |
| [places-in-a-script](places-in-a-script.kav) | places | positive | a script's top level, with no `main` |
| [mix-match-on-the-error](mix-match-on-the-error.kav) | mix | positive | `catch` with a `match` on the `AiError` |
| [mix-asks-in-a-handler.cases.toml](mix-asks-in-a-handler.cases.toml) | mix | positive, 8 rows | an agent's handler asks with its model, two, three and five functions down, with a lambda's or closure's prompt, through a generic function, in a loop |
| [mix-limit-ai-count-refuses-the-third](mix-limit-ai-count-refuses-the-third.kav) | mix | positive | `limit Ai { count <= 2 per day }` refuses the third ask before it takes an answer |
| [mix-asks-from-tasks](mix-asks-from-tasks.kav) | mix | positive | asks from three tasks each take one scripted answer |
| [mix-ask-under-a-time-limit](mix-ask-under-a-time-limit.kav) | mix | positive | an ask under `.timeout` and `within`, and a scripted `TimedOut` caught |
| [edges.cases.toml](edges.cases.toml) | edges | positive, 3 rows | a list of one model, the same model twice, two models: `NoKey` never moves on |
| [edges-scripted-min-max.cases.toml](edges-scripted-min-max.cases.toml) | edges | positive, values.toml rows | each whole-number and sized type's smallest and largest value as answers |
| [edges-scripted-one-past.cases.toml](edges-scripted-one-past.cases.toml) | edges | failure, 10 rows | an answer one past what its type holds is a panic, so the test fails |
| [misuse-needs-ai](misuse-needs-ai.kav) | misuse | negative | a function without `Ai` |
| [misuse-missing-try](misuse-missing-try.kav) | misuse | negative | the result taken without `try` |
| [misuse-secret-in-prompt](misuse-secret-in-prompt.kav) | misuse | negative | a secret in the prompt |
| [misuse-type-that-holds-itself](misuse-type-that-holds-itself.kav) | misuse | negative | a record that holds itself has no schema |
| [misuse-types-with-no-schema.cases.toml](misuse-types-with-no-schema.cases.toml) | misuse | negative, 6 rows | `Bytes`, a set, a function, and types that hold them |
| [misuse-a-models-numbers.cases.toml](misuse-a-models-numbers.cases.toml) | misuse | negative, 3 rows | `max_tokens` past 128,000, `retries` below 0 |
| [fails-key-not-set-ends-main](fails-key-not-set-ends-main.kav) | fails | failure | `NoKey` passed on with `try` ends `main` with exit code 1 |
| [recipes-tag-reviews-offline](recipes-tag-reviews-offline.kav) | recipes | positive | reviews tagged by the model, or from their stars when it can't be reached |
| [stages-test-block-gets-generated-answers](stages-test-block-gets-generated-answers.kav) | stages | positive | under `kavach test`, a `test` block's ask gets a generated answer of its type (11.8) |
| [stages-dry-run-answers-without-a-model](stages-dry-run-answers-without-a-model.kav) | stages | positive | `kavach run --dry-run` answers with a generated value that fits the type |
| n/a | layout | | made by the tool from the cases above; no line break changes an ask's meaning (1.1) |

Already in the conformance tests: scripted answers in order, an answer that isn't a valid `T`, answers that run out ([tests/conformance/11-testing](../../../conformance/11-testing/README.md)); `AiError`'s variants, a `Model` with `temperature`, model lists, prices and counts, dicts and tuples on the wire ([tests/conformance/08-capabilities](../../../conformance/08-capabilities/README.md)). Not written: answers, fallbacks that move on, retries and costs, which need a fake provider server; the format has no way to start one.
