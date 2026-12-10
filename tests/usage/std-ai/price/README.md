# std.ai.Anthropic.price

`p.price(model: String) -> Price?`: the price of a model's tokens, dated, with its source; `none` when not known, never 0. Spec [8.4](../../../../docs/spec/08-capabilities-and-agents/04-typed-ai-calls.md).

| Case | Category | Check | About |
|---|---|---|---|
| [basic-a-listed-model](basic-a-listed-model.kav) | basic | positive | a price from Kavach's own table |
| [forms-named-arguments.cases.toml](../forms-named-arguments.cases.toml) | forms | positive, 1 row | arguments by name, and the call through the interface |
| [inputs-values-from-elsewhere.cases.toml](../inputs-values-from-elsewhere.cases.toml) | inputs | positive, 1 row | arguments from variables, expressions and calls |
| [types-each-type.cases.toml](../types-each-type.cases.toml) | types | positive, 1 row | the types it takes and gives, written out |
| [nest-inside-expressions.cases.toml](../nest-inside-expressions.cases.toml) | nest | positive, 1 row | inside another expression |
| [chain-results-feed-on.cases.toml](../chain-results-feed-on.cases.toml) | chain | positive, 1 row | its result feeds the next call |
| [places-where-it-may-appear.cases.toml](../places-where-it-may-appear.cases.toml) | places | positive, 1 row | in a module constant, a provider of the program's own, a lambda, a loop and a task |
| [mix-with-other-features.cases.toml](../mix-with-other-features.cases.toml) | mix | positive, 1 row | with tuples, optionals, `if let`, `match`, lists and dicts |
| [edges-limits.cases.toml](../edges-limits.cases.toml) | edges | positive, 1 row | each status Anthropic gives, empty and Unicode prompts, unknown names |
| [misuse-wrong-arguments.cases.toml](../misuse-wrong-arguments.cases.toml) | misuse | negative, 1 row | arguments missing, extra or of the wrong type |
| [recipes-the-shops-own-price-wins](recipes-the-shops-own-price-wins.kav) | recipes | positive | the spec's shop gives its own negotiated price for one model and passes the others on, so each price says where it came from |
| n/a | layout | | made by the tool from the other cases (format.md): no line break changes what a call means |
| n/a | fails | | a provider's methods are plain functions with no contract and no error (8.4): a reply that means trouble is a `Reply.Problem`, a value |
| n/a | stages | | no contract on a value, so a value known while compiling and one worked out while running give the same |
