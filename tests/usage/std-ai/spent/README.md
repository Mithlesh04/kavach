# std.ai.spent

`ai.spent(by: String = …) -> Spent`: what every `ask` of the run took so far, or one agent's with `by:`. It needs no capability. Spec [8.4](../../../../docs/spec/08-capabilities-and-agents/04-typed-ai-calls.md).

| Case | Category | Check | About |
|---|---|---|---|
| [basic-no-asks-yet](basic-no-asks-yet.kav) | basic | positive | nothing spent before any ask |
| [basic-scripted-asks-add-nothing](basic-scripted-asks-add-nothing.kav) | basic | positive | asks a test scripts reach no model, so they add nothing |
| [forms-named-arguments.cases.toml](../forms-named-arguments.cases.toml) | forms | positive, 1 row | arguments by name, and the call through the interface |
| [inputs-values-from-elsewhere.cases.toml](../inputs-values-from-elsewhere.cases.toml) | inputs | positive, 1 row | arguments from variables, expressions and calls |
| [types-each-type.cases.toml](../types-each-type.cases.toml) | types | positive, 1 row | the types it takes and gives, written out |
| [nest-inside-expressions.cases.toml](../nest-inside-expressions.cases.toml) | nest | positive, 1 row | inside another expression |
| [chain-results-feed-on.cases.toml](../chain-results-feed-on.cases.toml) | chain | positive, 1 row | its result feeds the next call |
| [places-where-it-may-appear.cases.toml](../places-where-it-may-appear.cases.toml) | places | positive, 1 row | in a module constant, a provider of the program's own, a lambda, a loop and a task |
| [mix-with-other-features.cases.toml](../mix-with-other-features.cases.toml) | mix | positive, 1 row | with tuples, optionals, `if let`, `match`, lists and dicts |
| [edges-limits.cases.toml](../edges-limits.cases.toml) | edges | positive, 1 row | each status Anthropic gives, empty and Unicode prompts, unknown names |
| [misuse-wrong-arguments.cases.toml](../misuse-wrong-arguments.cases.toml) | misuse | negative, 1 row | arguments missing, extra or of the wrong type |
| [recipes-a-report-at-the-end-of-a-run](recipes-a-report-at-the-end-of-a-run.kav) | recipes | positive | a batch job prints what its asks took at the end of its run; with no asks, the cost is not known |
| n/a | layout | | made by the tool from the other cases (format.md): no line break changes what a call means |
| n/a | stages | | no contract on a value, so a value known while compiling and one worked out while running give the same |
| n/a | fails | | it has no contract and no error: it always gives the totals so far |
