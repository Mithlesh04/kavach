# std.ai.Anthropic.check

`p.check(model: Model) -> [String]`: the settings of `model` this provider can't take, each with why; run when the program is built, on each `Model` it writes. Spec [8.4](../../../../docs/spec/08-capabilities-and-agents/04-typed-ai-calls.md).

| Case | Category | Check | About |
|---|---|---|---|
| [basic-a-model-it-takes](basic-a-model-it-takes.kav) | basic | positive | nothing to refuse in a plain model |
| [forms-named-arguments.cases.toml](../forms-named-arguments.cases.toml) | forms | positive, 1 row | arguments by name, and the call through the interface |
| [inputs-values-from-elsewhere.cases.toml](../inputs-values-from-elsewhere.cases.toml) | inputs | positive, 1 row | arguments from variables, expressions and calls |
| [types-each-type.cases.toml](../types-each-type.cases.toml) | types | positive, 1 row | the types it takes and gives, written out |
| [nest-inside-expressions.cases.toml](../nest-inside-expressions.cases.toml) | nest | positive, 1 row | inside another expression |
| [chain-results-feed-on.cases.toml](../chain-results-feed-on.cases.toml) | chain | positive, 1 row | its result feeds the next call |
| [places-where-it-may-appear.cases.toml](../places-where-it-may-appear.cases.toml) | places | positive, 1 row | in a module constant, a provider of the program's own, a lambda, a loop and a task |
| [mix-with-other-features.cases.toml](../mix-with-other-features.cases.toml) | mix | positive, 1 row | with tuples, optionals, `if let`, `match`, lists and dicts |
| [edges-limits.cases.toml](../edges-limits.cases.toml) | edges | positive, 1 row | each status Anthropic gives, empty and Unicode prompts, unknown names |
| [misuse-wrong-arguments.cases.toml](../misuse-wrong-arguments.cases.toml) | misuse | negative, 1 row | arguments missing, extra or of the wrong type |
| [stages-thinking-off-on-opus-written](stages-thinking-off-on-opus-written.kav) | stages | negative | `check` runs while the program is built on each `Model` it writes, so `thinking: false` on `claude-opus-5-5`, which always thinks first, is a compile error at that `Model` |
| [recipes-offer-only-models-the-provider-takes](recipes-offer-only-models-the-provider-takes.kav) | recipes | positive | a settings screen offers only the models whose settings the provider takes, by asking `check` of each |
| n/a | layout | | made by the tool from the other cases (format.md): no line break changes what a call means |
| n/a | fails | | a provider's methods are plain functions with no contract and no error (8.4): a reply that means trouble is a `Reply.Problem`, a value |
