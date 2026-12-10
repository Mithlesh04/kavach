# std.ai.Anthropic.read

`p.read(call: AskCall, reply: HttpReply) -> Reply`: what came back, an answer or why there is none; `Anthropic()` reads a 401 as a bad key. Spec [8.4](../../../../docs/spec/08-capabilities-and-agents/04-typed-ai-calls.md).

| Case | Category | Check | About |
|---|---|---|---|
| [basic-a-bad-key](basic-a-bad-key.kav) | basic | positive | a 401 read as a bad key |
| [forms-named-arguments.cases.toml](../forms-named-arguments.cases.toml) | forms | positive, 1 row | arguments by name, and the call through the interface |
| [inputs-values-from-elsewhere.cases.toml](../inputs-values-from-elsewhere.cases.toml) | inputs | positive, 1 row | arguments from variables, expressions and calls |
| [types-each-type.cases.toml](../types-each-type.cases.toml) | types | positive, 1 row | the types it takes and gives, written out |
| [nest-inside-expressions.cases.toml](../nest-inside-expressions.cases.toml) | nest | positive, 1 row | inside another expression |
| [places-where-it-may-appear.cases.toml](../places-where-it-may-appear.cases.toml) | places | positive, 1 row | in a module constant, a provider of the program's own, a lambda, a loop and a task |
| [mix-with-other-features.cases.toml](../mix-with-other-features.cases.toml) | mix | positive, 1 row | with tuples, optionals, `if let`, `match`, lists and dicts |
| [edges-limits.cases.toml](../edges-limits.cases.toml) | edges | positive, 8 rows | each status Anthropic gives, empty and Unicode prompts, unknown names |
| [misuse-wrong-arguments.cases.toml](../misuse-wrong-arguments.cases.toml) | misuse | negative, 1 row | arguments missing, extra or of the wrong type |
| [recipes-a-status-page-of-what-is-retried](recipes-a-status-page-of-what-is-retried.kav) | recipes | positive | an operations page lists what each reply of Anthropic's means and whether `ask` sends it again |
| n/a | layout | | made by the tool from the other cases (format.md): no line break changes what a call means |
| n/a | fails | | a provider's methods are plain functions with no contract and no error (8.4): a reply that means trouble is a `Reply.Problem`, a value |
| n/a | stages | | no contract on a value, so a value known while compiling and one worked out while running give the same |
| n/a | chain | | it gives a `Reply`, a union with no methods to chain; its parts are read with `match` |
