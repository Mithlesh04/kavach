# return

`return value` leaves the function at once with `value`; in a function with no `->`, a bare `return` leaves it with nothing. Inside a lambda, `return` ends only that call of the lambda. Spec [3.1](../../../../docs/spec/03-functions.md#31-declaring-functions), [3.3](../../../../docs/spec/03-functions.md#33-lambdas).

| Case | Category | Check | About |
|---|---|---|---|
| [basic-guard-clause](basic-guard-clause.kav) | basic | positive | leave early with a value |
| [forms-no-value](forms-no-value.kav) | forms | positive | a bare `return` in a function with no `->` |
| [forms-return-none](forms-return-none.kav) | forms | positive | `return none` from a function giving an optional |
| [places-in-a-lambda](places-in-a-lambda.kav) | places | positive | ends one call of the lambda; `map` goes on |
| [places-in-a-while-loop](places-in-a-while-loop.kav) | places | positive | leaves the loop and the function |
| [../for/places-return-from-loop](../for/places-return-from-loop.kav) | places | positive | inside a `for` loop |
| [conformance: return-leaves-loops-and-match](../../../conformance/03-functions/return-leaves-loops-and-match.kav) | places | conformance | nested loops and `match` arms |
| [mix-in-a-catch-handler](mix-in-a-catch-handler.kav) | mix | positive | a `catch` handler that returns |
| [misuse-value-of-the-wrong-type](misuse-value-of-the-wrong-type.kav) | misuse | negative | text returned from a function giving an `Int` |
| [conformance: a-function-without-arrow-cant-return-a-value](../../../conformance/03-functions/a-function-without-arrow-cant-return-a-value.kav) | misuse | conformance | a value returned from a function with no `->` |
| [conformance: a-function-with-a-value-cant-return-nothing](../../../conformance/03-functions/a-function-with-a-value-cant-return-nothing.kav) | misuse | conformance | a bare `return` in a function with `->` |
| [recipes-first-overdue-invoice](recipes-first-overdue-invoice.kav) | recipes | positive | the first late invoice, found early |
| [a-result-that-always-breaks-an-ensure](../../../conformance/07-contracts/a-result-that-always-breaks-an-ensure.kav) | stages | conformance | a known value returned that breaks an `ensure` is a compile error |
| [a-result-the-compiler-cant-know-is-checked-when-it-runs](../../../conformance/07-contracts/a-result-the-compiler-cant-know-is-checked-when-it-runs.kav) | stages | conformance | a returned value the compiler can't know is checked while running |
| n/a | layout | | made by the tool from other cases |
