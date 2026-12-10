# std.ai.Anthropic.auth

`p.auth(model: Model) -> Auth`: where the key goes in a request, which the runtime reads and fills in; `Anthropic()` puts it in the header `x-api-key`. Spec [8.4](../../../../docs/spec/08-capabilities-and-agents/04-typed-ai-calls.md).

| Case | Category | Check | About |
|---|---|---|---|
| [basic-the-key-goes-in-a-header](basic-the-key-goes-in-a-header.kav) | basic | positive | the header the key goes in |
| [forms-named-arguments.cases.toml](../forms-named-arguments.cases.toml) | forms | positive, 1 row | arguments by name, and the call through the interface |
| [inputs-values-from-elsewhere.cases.toml](../inputs-values-from-elsewhere.cases.toml) | inputs | positive, 1 row | arguments from variables, expressions and calls |
| [types-each-type.cases.toml](../types-each-type.cases.toml) | types | positive, 1 row | the types it takes and gives, written out |
| [nest-inside-expressions.cases.toml](../nest-inside-expressions.cases.toml) | nest | positive, 1 row | inside another expression |
| [places-where-it-may-appear.cases.toml](../places-where-it-may-appear.cases.toml) | places | positive, 1 row | in a module constant, a provider of the program's own, a lambda, a loop and a task |
| [mix-with-other-features.cases.toml](../mix-with-other-features.cases.toml) | mix | positive, 1 row | with tuples, optionals, `if let`, `match`, lists and dicts |
| [misuse-wrong-arguments.cases.toml](../misuse-wrong-arguments.cases.toml) | misuse | negative, 1 row | arguments missing, extra or of the wrong type |
| [recipes-a-gateway-that-takes-a-bearer-token](recipes-a-gateway-that-takes-a-bearer-token.kav) | recipes | positive | a company gateway speaks Anthropic's API but takes its key as a bearer token, so its provider changes only `auth` |
| n/a | layout | | made by the tool from the other cases (format.md): no line break changes what a call means |
| n/a | fails | | a provider's methods are plain functions with no contract and no error (8.4): a reply that means trouble is a `Reply.Problem`, a value |
| n/a | stages | | no contract on a value, so a value known while compiling and one worked out while running give the same |
| n/a | edges | | Anthropic's key goes in `x-api-key` for every model, so no model is an edge |
| n/a | chain | | it gives an `Auth`, a union with no methods to chain |
