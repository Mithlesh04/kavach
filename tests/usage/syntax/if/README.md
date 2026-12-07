# if

`if cond { … } else { … }` runs one block by a `Bool` condition, with no truthiness. It is an expression: `const label = if paid { "paid" } else { "due" }`.

Spec: [4.1 if / else](../../../../docs/spec/04-control-flow.md#41-if--else). Usage cases written from the spec; the rules themselves are checked in [tests/conformance/04-control-flow](../../../conformance/04-control-flow/).

| Case | Category | Check | About |
|---|---|---|---|
| [basic-stock-message](basic-stock-message.kav) | basic | positive | if runs one block or the other, by a Bool condition. |
| [forms-else-if-chain](forms-else-if-chain.kav) | forms | positive | else if chains test conditions in order, and the first that holds wins. |
| [forms-no-else](forms-no-else.kav) | forms | positive | An if with no else runs its block only when the condition holds. |
| [forms-value-as-argument](forms-value-as-argument.kav) | forms | positive | An if is an expression, so it can be written straight as an argument. |
| [places-lambda](places-lambda.kav) | places | positive | An if is the body of a lambda that clamps negative numbers to zero. |
| [places-module-constant](places-module-constant.kav) | places | positive | A module constant may take its value from an if over other constants. |
| [mix-gives-optional](mix-gives-optional.kav) | mix | positive | An if whose one branch is none and the other an Int gives an Int?. |
| [misuse-optional-condition](misuse-optional-condition.kav) | misuse | negative | An optional is not a condition: there is no truthiness, so test it with if let or compare with none. |
| [recipes-ticket-price](recipes-ticket-price.kav) | recipes | positive | A ticket's price is chosen by age with an else-if chain that gives a value. |
| [stages-test-keeps-a-known-let-unchecked](stages-test-keeps-a-known-let-unchecked.kav) | stages | positive | Once an if tests a let, the let is no longer a known value, so a division by it in the branch is not refused while compiling, and the run takes the else. |
