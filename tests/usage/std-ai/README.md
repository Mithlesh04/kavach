# std-ai

Usage cases for `std.ai`: the models `ask` uses, the `Provider` interface and its `Anthropic` implementation, and what asks take ([spec 8.4](../../../docs/spec/08-capabilities-and-agents/04-typed-ai-calls.md)). `ask<T>` itself is a keyword, in [syntax](../syntax/); `std.agents` has [its own group](../std-agents/README.md).

Models and providers are experimental (spec [12.8](../../../docs/spec/12-maintainability.md#128-stable-and-experimental-features), decision 0190), so each item has a `basic` case only; the other categories wait until they are stable. No case calls a model or the network: a provider's methods are plain functions, called here on `Anthropic()` with requests and replies written in the case. Many more rules are in the conformance tests (`tests/conformance/08-capabilities/`).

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

## Not covered yet

- `ai.ask_full<T>`'s `usage`, `cost` and `model`: they need a model's real answer, from the network or a fake server whose address is known when the program is built; a case is one program. Its `value` is covered with a test's scripted answer (11.8).
