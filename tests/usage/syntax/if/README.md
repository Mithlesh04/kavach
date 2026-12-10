# if

`if cond { … } else { … }` runs one block by a `Bool` condition, with no truthiness. It is an expression: `const label = if paid { "paid" } else { "due" }`.

Spec: [4.1 if / else](../../../../docs/spec/04-control-flow.md#41-if--else). Usage cases written from the spec; the rules themselves are checked in [tests/conformance/04-control-flow](../../../conformance/04-control-flow/).

| Case | Category | Check | About |
|---|---|---|---|
| [basic-stock-message](basic-stock-message.kav) | basic | positive | if runs one block or the other, by a Bool condition. |
| [forms-else-if-chain](forms-else-if-chain.kav) | forms | positive | else if chains test conditions in order, and the first that holds wins. |
| [forms-no-else](forms-no-else.kav) | forms | positive | An if with no else runs its block only when the condition holds. |
| [forms-value-as-argument](forms-value-as-argument.kav) | forms | positive | An if is an expression, so it can be written straight as an argument. |
| [forms-in-a-list-literal.cases.toml](forms-in-a-list-literal.cases.toml) | forms | positive, 5 rows | an `if` inside a list literal: no `else`, with `else`, `else if`, `if let` with `else`, the last line of a list literal's `for` |
| [layout.matrix.toml](layout.matrix.toml) | layout | positive, matrix | every type of values.toml as the branches' value × 9 layouts (one line, blocks over lines, condition broken after `and` or in parentheses before it, an `else if` chain, `else` on the next line inside parentheses, comments, kept in a `const`, a block comment over lines), pairwise |
| [layout-brace-on-the-next-line](layout-brace-on-the-next-line.kav) | layout | negative | the `{` on the line after the condition ends the statement (1.1) |
| [inputs.cases.toml](inputs.cases.toml) | inputs | positive, 14 rows | the condition from a literal, a `const`, a changed `let`, a comparison, a chained comparison, `and`/`or`/`not`, a call, a method, a field, an item, an `if`, a `match`, `??`, an optional compared |
| [types.matrix.toml](types.matrix.toml) | types | positive; matrix, pairwise | an `if` giving every type of values.toml: a function's result, a typed `const`, an `else if` branch, an argument |
| [nest.cases.toml](nest.cases.toml) | nest | positive, 11 rows | in an `if` branch, an `else`, a condition, both branches of a value, a `match` arm, a `for`, a `while`, a template, a list literal, arithmetic, a lambda |
| [chain.cases.toml](chain.cases.toml) | chain | positive, 6 rows | `(if …)` then `upper`, `abs`, `sort`, `split` and `len`, `map` and `sort` |
| [places-lambda](places-lambda.kav) | places | positive | An if is the body of a lambda that clamps negative numbers to zero. |
| [places-module-constant](places-module-constant.kav) | places | positive | A module constant may take its value from an if over other constants. |
| [places.cases.toml](places.cases.toml) | places | positive, 9 rows | a function, a method, a parameter's default, a `require`, a task, a spawned block, a loop, a `match` arm, a `return` |
| [mix-gives-optional](mix-gives-optional.kav) | mix | positive | An if whose one branch is none and the other an Int gives an Int?. |
| [edges.cases.toml](edges.cases.toml) | edges | positive, 9 rows | the branch not taken never runs, no `else`, six branches, five levels deep, Unicode, empty text, the largest `Int`, the condition worked out once, a `none` branch |
| [misuse-optional-condition](misuse-optional-condition.kav) | misuse | negative | An optional is not a condition: there is no truthiness, so test it with if let or compare with none. |
| [misuse-conditions.cases.toml](misuse-conditions.cases.toml) | misuse | negative, 4 rows | an `Int`, a `String`, a list, and `=` as the condition |
| [fails.cases.toml](fails.cases.toml) | fails | failure, 2 rows | the condition panics before either branch runs |
| [recipes-ticket-price](recipes-ticket-price.kav) | recipes | positive | A ticket's price is chosen by age with an else-if chain that gives a value. |
| [stages-test-keeps-a-known-let-unchecked](stages-test-keeps-a-known-let-unchecked.kav) | stages | positive | Once an if tests a let, the let is no longer a known value, so a division by it in the branch is not refused while compiling, and the run takes the else. |
