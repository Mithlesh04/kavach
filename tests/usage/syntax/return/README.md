# return

`return value` leaves the function at once with `value`; in a function with no `->`, a bare `return` leaves it with nothing. Inside a lambda, `return` ends only that call of the lambda. Spec [3.1](../../../../docs/spec/03-functions.md#31-declaring-functions), [3.3](../../../../docs/spec/03-functions.md#33-lambdas).

| Case | Category | Check | About |
|---|---|---|---|
| [basic-guard-clause](basic-guard-clause.kav) | basic | positive | leave early with a value |
| [forms-no-value](forms-no-value.kav) | forms | positive | a bare `return` in a function with no `->` |
| [forms-return-none](forms-return-none.kav) | forms | positive | `return none` from a function giving an optional |
| [inputs.cases.toml](inputs.cases.toml) | inputs | positive, 11 rows | the value a literal, a `const`, a `let`, an expression, a call, a method, a module constant, an `if`, a `match`, a field, a template |
| [types.matrix.toml](types.matrix.toml) | types | positive, matrix, pairwise | every type in values.toml returned early from a function, a method, a generic function, a lambda, a function giving an optional |
| [nest.cases.toml](nest.cases.toml) | nest | positive, 6 rows | two loops deep, a `match` arm in a loop, a `while` in a `for`, a `provide` block, an `if` in an `else`, a labeled loop |
| n/a | chain | | `return` leaves the function, so nothing after it in the expression runs; it gives no value to chain (3.1) |
| [places-in-a-lambda](places-in-a-lambda.kav) | places | positive | ends one call of the lambda; `map` goes on |
| [places-in-a-while-loop](places-in-a-while-loop.kav) | places | positive | leaves the loop and the function |
| [places-in-a-list-literal-for](places-in-a-list-literal-for.kav) | places | positive | inside a list literal's `for`: leaves the function, the list is dropped |
| [../for/places-return-from-loop](../for/places-return-from-loop.kav) | places | positive | inside a `for` loop |
| [conformance: return-leaves-loops-and-match](../../../conformance/03-functions/return-leaves-loops-and-match.kav) | places | conformance | nested loops and `match` arms |
| [mix-in-a-catch-handler](mix-in-a-catch-handler.kav) | mix | positive | a `catch` handler that returns |
| [edges.cases.toml](edges.cases.toml) | edges | positive, 7 rows | a bare `return` ends `main`, `return` on the last line, an empty list, empty text, a tuple, the largest `Int`, `none` then a value |
| [misuse-value-of-the-wrong-type](misuse-value-of-the-wrong-type.kav) | misuse | negative | text returned from a function giving an `Int` |
| [conformance: a-function-without-arrow-cant-return-a-value](../../../conformance/03-functions/a-function-without-arrow-cant-return-a-value.kav) | misuse | conformance | a value returned from a function with no `->` |
| [conformance: a-function-with-a-value-cant-return-nothing](../../../conformance/03-functions/a-function-with-a-value-cant-return-nothing.kav) | misuse | conformance | a bare `return` in a function with `->` |
| n/a | fails | | `return` itself never fails while running (3.1); a value it gives that breaks an `ensure` is the contract's failure, linked under stages |
| [recipes-first-overdue-invoice](recipes-first-overdue-invoice.kav) | recipes | positive | the first late invoice, found early |
| [a-result-that-always-breaks-an-ensure](../../../conformance/07-contracts/a-result-that-always-breaks-an-ensure.kav) | stages | conformance | a known value returned that breaks an `ensure` is a compile error |
| [a-result-the-compiler-cant-know-is-checked-when-it-runs](../../../conformance/07-contracts/a-result-the-compiler-cant-know-is-checked-when-it-runs.kav) | stages | conformance | a returned value the compiler can't know is checked while running |
| [layout.matrix.toml](layout.matrix.toml) | layout | positive; matrix, pairwise | the value over lines (parentheses, a method on the next line, `??` at a line's end, a list, an `if`) or after comments × every type |
| [layout-a-line-break-after-return](layout-a-line-break-after-return.kav) | layout | positive | a `return` alone on its line: the call below it is not its value and never runs |
