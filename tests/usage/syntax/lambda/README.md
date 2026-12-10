# lambda

`x => x * 2`, `(a, b) => a + b`, `() => 42` or a block body: a function written where it is used. Its parameter types come from where it is used. It keeps a copy of each outside value it uses, taken when it is made, and a `return`, `try` or `fail` inside it belongs to it. In an argument, `.len()` is a lambda over one value. Spec [3.3](../../../../docs/spec/03-functions.md#33-lambdas).

| Case | Category | Check | About |
|---|---|---|---|
| [basic-map-times-ten](basic-map-times-ten.kav) | basic | positive | a lambda given to `map` |
| [forms.cases.toml](forms.cases.toml) | forms | positive, 10 rows | one, two or no parameters, a block body, a typed parameter, a typed variable, dot shorthand |
| [places.cases.toml](places.cases.toml) | places | positive, 9 rows | a module constant, a record field, a list, a function's result, a `match` arm, a loop, a task, a `require`, a template |
| [mix-match-in-the-body](mix-match-in-the-body.kav) | mix | positive | a `match` over a union as the body |
| [mix-optional-default](mix-optional-default.kav) | mix | positive | `??` inside a lambda |
| [edges-empty-list](edges-empty-list.kav) | edges | positive | `map` over an empty list |
| [misuse-assign-to-a-parameter](misuse-assign-to-a-parameter.kav) | misuse | negative | a lambda's parameter is a `const` |
| [recipes-shout-long-words](recipes-shout-long-words.kav) | recipes | positive | `filter`, `map` and `join` with dot shorthand |
| [layout.matrix.toml](layout.matrix.toml) | layout | positive; matrix, pairwise | 0, 1, 2 and 9 typed parameters × every type × 14 layouts, in a `const` or as an argument: one line, block bodies over lines or on one, parameters over lines, breaks before and after `=>` in an argument, comments |
| [layout-a-break-before-the-arrow](layout-a-break-before-the-arrow.kav) | layout | negative | at the start of a statement a break before `=>` ends it |
| n/a | stages | | a lambda has no contract or example of its own, and the compiler knows no more and no less in it than in a function's body: [fn's stages case](../fn/stages-test-finds-an-overflow.kav) covers it |
| [inputs.cases.toml](inputs.cases.toml) | inputs | positive, 12 rows | called with a literal, a `const`, a changed `let`, an expression, a call, a method, a field, an item, a template, another lambda's call, its own result, an `if` |
| [types.matrix.toml](types.matrix.toml) | types | positive; matrix, pairwise | every type of values.toml through a typed parameter, a typed variable, `map`, a block body |
| [nest.cases.toml](nest.cases.toml) | nest | positive, 7 rows | a lambda giving a lambda, in a lambda's body, calling another, in a `match` arm in a lambda, in a `for`, `filter` in `map`, dot shorthand inside |
| [chain.cases.toml](chain.cases.toml) | chain | positive, 6 rows | `map`, `filter`, `sum`, `join`, `sort_by` with lambdas; a lambda's result then a method; a lambda from a call, then called |
| [fails-a-try-ends-the-lambdas-call](fails-a-try-ends-the-lambdas-call.kav) | fails | failure | a `try` in a lambda ends that call; `map` passes the error on to `main` |
| [fails-a-panic-in-the-body](fails-a-panic-in-the-body.kav) | fails | failure | an index past the end inside the lambda panics |

Function types, `inout` and the declare forms are in [fn/forms-declare.matrix.toml](../fn/forms-declare.matrix.toml) (form `lambda`).

Already covered by the conformance tests, so not written again: [lambdas](../../../conformance/03-functions/lambdas.kav), [lambda-types-come-from-use](../../../conformance/03-functions/lambda-types-come-from-use.kav), [lambdas-copy-what-they-use](../../../conformance/03-functions/lambdas-copy-what-they-use.kav), [lambdas-change-a-copy](../../../conformance/03-functions/lambdas-change-a-copy.kav) (the warning), [a-lambdas-return-is-its-own](../../../conformance/03-functions/a-lambdas-return-is-its-own.kav), [a-lambdas-try-is-its-own](../../../conformance/03-functions/a-lambdas-try-is-its-own.kav), [dot-shorthand](../../../conformance/03-functions/dot-shorthand.kav), [lambda-cannot-change-a-captured-const](../../../conformance/03-functions/lambda-cannot-change-a-captured-const.kav) and [a-lambda-takes-as-many-parameters-as-its-type](../../../conformance/03-functions/a-lambda-takes-as-many-parameters-as-its-type.kav).
