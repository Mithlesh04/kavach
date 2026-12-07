# kavach-toml/ai

`[ai] provider`: whose API `ask` uses, `"anthropic"` the only value ([8.4](../../../../docs/spec/08-capabilities-and-agents/04-typed-ai-calls.md), [10.11](../../../../docs/spec/10-modules-and-packages/11-settings-reference.md)). Keys and models are never settings of `kavach.toml`.

| Case | Category | Check | About |
|---|---|---|---|
| [basic-provider](basic-provider.kav) | basic | positive | `provider = "anthropic"` is valid |
| [misuse-unknown-key.cases.toml](misuse-unknown-key.cases.toml) | misuse | negative, 3 rows | `api_key`, `model` and other keys `[ai]` doesn't have |
| n/a | misuse | | another provider's name: the spec doesn't say what happens |
| n/a | stages | | `provider` has one value, and calling a model needs a network |
