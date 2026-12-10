# std-ai

Usage cases for `std.ai`: the models `ask` uses, the `Provider` interface and its `Anthropic` implementation, and what asks take ([spec 8.4](../../../docs/spec/08-capabilities-and-agents/04-typed-ai-calls.md)). `ask<T>` itself is a keyword, in [syntax](../syntax/); `std.agents` has [its own group](../std-agents/README.md).

Models and providers are experimental (spec [12.8](../../../docs/spec/12-maintainability.md#128-stable-and-experimental-features)); they are still covered in every category (format.md), and their cases are rewritten when they change. No case calls a model or the network: a provider's methods are plain functions, called here on `Anthropic()` with requests and replies written in the case. Many more rules are in the conformance tests (`tests/conformance/08-capabilities/`).

| Folder | Item | About |
|---|---|---|
| [check](check/README.md) | `std.ai.Anthropic.check` | the settings of a model it can't take |
| [key-variable](key-variable/README.md) | `std.ai.Anthropic.key_variable` | the variable holding the key |
| [auth](auth/README.md) | `std.ai.Anthropic.auth` | where the key goes |
| [request](request/README.md) | `std.ai.Anthropic.request` | the request for one `ask` |
| [read](read/README.md) | `std.ai.Anthropic.read` | an answer, or why there is none |
| [price](price/README.md) | `std.ai.Anthropic.price` | the price of a model's tokens |
| [count-request](count-request/README.md) | `std.ai.Anthropic.count_request` | the request that counts tokens |
| [read-count](read-count/README.md) | `std.ai.Anthropic.read_count` | the count in its reply |
| [estimate](estimate/README.md) | `std.ai.Anthropic.estimate` | a count made without the network |
| [count](count/README.md) | `std.ai.count` | a prompt's tokens before sending |
| [spent](spent/README.md) | `std.ai.spent` | what the run's asks took |
| [ask-full](ask-full/README.md) | `std.ai.ask_full` | an answer with what it took |
| [chain-in-a-test.cases.toml](chain-in-a-test.cases.toml) | chain | 2 | its result feeds the next call, in a test |
| [chain-results-feed-on.cases.toml](chain-results-feed-on.cases.toml) | chain | 7 | its result feeds the next call |
| [edges-in-a-test.cases.toml](edges-in-a-test.cases.toml) | edges | 2 | an empty prompt, a `Bool` answer |
| [edges-limits.cases.toml](edges-limits.cases.toml) | edges | 15 | each status Anthropic gives, empty and Unicode prompts, unknown names |
| [fails-in-a-test.cases.toml](fails-in-a-test.cases.toml) | fails | 3 | a scripted error, answers that run out, an answer of the wrong type: the test fails |
| [forms-asks-in-a-test.cases.toml](forms-asks-in-a-test.cases.toml) | forms | 2 | other ways to write it, in a test |
| [forms-named-arguments.cases.toml](forms-named-arguments.cases.toml) | forms | 10 | arguments by name, and the call through the interface |
| [inputs-in-a-test.cases.toml](inputs-in-a-test.cases.toml) | inputs | 2 | arguments from variables and expressions, in a test |
| [inputs-values-from-elsewhere.cases.toml](inputs-values-from-elsewhere.cases.toml) | inputs | 9 | arguments from variables, expressions and calls |
| [misuse-needs-ai.cases.toml](misuse-needs-ai.cases.toml) | misuse | 2 | called where `Ai` isn't listed |
| [misuse-wrong-arguments.cases.toml](misuse-wrong-arguments.cases.toml) | misuse | 10 | arguments missing, extra or of the wrong type |
| [mix-in-a-test.cases.toml](mix-in-a-test.cases.toml) | mix | 2 | with `catch`, `match` and `if`, in a test |
| [mix-with-other-features.cases.toml](mix-with-other-features.cases.toml) | mix | 10 | with tuples, optionals, `if let`, `match`, lists and dicts |
| [nest-in-a-test.cases.toml](nest-in-a-test.cases.toml) | nest | 2 | inside another expression, in a test |
| [nest-inside-expressions.cases.toml](nest-inside-expressions.cases.toml) | nest | 10 | inside another expression |
| [places-in-a-test.cases.toml](places-in-a-test.cases.toml) | places | 2 | in a function and a loop, in a test |
| [places-where-it-may-appear.cases.toml](places-where-it-may-appear.cases.toml) | places | 10 | in a module constant, a provider of the program's own, a lambda, a loop and a task |
| [types-each-type.cases.toml](types-each-type.cases.toml) | types | 10 | the types it takes and gives, written out |
| [types-in-a-test.cases.toml](types-in-a-test.cases.toml) | types | 2 | the types it gives, in a test |

## Not covered yet

- `ai.ask_full<T>`'s `usage`, `cost` and `model`: they need a model's real answer, from the network or a fake server whose address is known when the program is built; a case is one program. Its `value` is covered with a test's scripted answer (11.8).
