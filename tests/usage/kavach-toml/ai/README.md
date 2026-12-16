# kavach-toml/ai

`[ai] provider`: whose API `ask` uses, `"anthropic"` the only value ([8.4](../../../../docs/spec/08-capabilities-and-agents/04-typed-ai-calls.md), [10.11](../../../../docs/spec/10-modules-and-packages/11-settings-reference.md)). Keys and models are never settings of `kavach.toml`.

| Case | Category | Check | About |
|---|---|---|---|
| [basic-provider](basic-provider.kav) | basic | positive | `provider = "anthropic"` is valid |
| [misuse-unknown-key.cases.toml](misuse-unknown-key.cases.toml) | misuse | negative, 3 rows | `api_key`, `model` and other keys `[ai]` doesn't have |
| [forms.cases.toml](forms.cases.toml) | forms | positive, 6 rows | under a header, as a dotted key, an inline table, a literal string, a quoted key, an empty section |
| [places.cases.toml](places.cases.toml) | places | positive, 2 rows | `[ai]` in a workspace root or a member |
| [mix-with-env-vars](mix-with-env-vars.kav) | mix | positive | `[ai]` beside `[capabilities]` and `[env.vars]` |
| [recipes-support-bot-settings](recipes-support-bot-settings.kav) | recipes | positive | a support project's provider and agents' folder, with its key in `.env` |
| [recipes-a-ticket-prompt-builder](recipes-a-ticket-prompt-builder.kav) | recipes | positive | a provider named, a prompt built before any call |
| [recipes-one-provider-for-a-workspace](recipes-one-provider-for-a-workspace.kav) | recipes | positive | the provider named once, in a workspace root |
| n/a | inputs, edges | | `provider` takes one value, `"anthropic"` (10.11), in [basic-provider](basic-provider.kav); another value's result isn't said (below) |
| n/a | types | | `provider` takes text only (10.11); another type isn't covered (group README) |
| n/a | nest | | `[ai]` has no sub-section (10.11) |
| n/a | chain | | a setting gives no value that feeds a next call |
| n/a | fails | | the setting fails nothing by itself: a failure comes from an `ask` call, which needs the network |
| n/a | layout | | TOML's own layout (spaces, comments, blank lines) is read by the TOML reader; the tool's layout variants rewrite Kavach code only |
| n/a | misuse | | another provider's name: the spec doesn't say what happens |
| [misuse-another-provider](misuse-another-provider.kav) | misuse | negative | `provider = "openai"` |
| n/a | stages | | `provider` has one value, and calling a model needs a network |
