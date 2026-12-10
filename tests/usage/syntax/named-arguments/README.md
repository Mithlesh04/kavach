# named-arguments

Any parameter can be passed by name, after the positional arguments. A parameter may have a default, which may read the parameters before it: `fn area(w: Int, h: Int = w) -> Int`. Spec [3.2](../../../../docs/spec/03-functions.md#32-named-arguments-and-defaults).

| Case | Category | Check | About |
|---|---|---|---|
| [basic-count-by-name](basic-count-by-name.kav) | basic | positive | a default left out, then given by name |
| [forms.cases.toml](forms.cases.toml) | forms | positive, 11 rows | literal, earlier-parameter, method-call and optional defaults; all left out; a later one named; a required one after a default; on a method |
| [inputs.cases.toml](inputs.cases.toml) | inputs | positive, 12 rows | a named argument from a literal, a `const`, a `let`, an expression, a call, a method, a field, a list item, an `if`, a `match`, `??` and a call with its own default |
| [types.matrix.toml](types.matrix.toml) | types | positive, matrix, pairwise | a defaulted and an optional parameter of every type in values.toml, given by name in four ways |
| [nest.cases.toml](nest.cases.toml) | nest | positive, 8 rows | a named call inside a named argument of itself, three deep, in a list, arithmetic, a template, a lambda; an `if` as the value |
| [chain.cases.toml](chain.cases.toml) | chain | positive, 5 rows | the result of a named call, then `upper`, `len`, `repeat`, or another named call |
| [places-task-and-lambda](places-task-and-lambda.kav) | places | positive | named arguments in a `spawn` call and inside a lambda |
| [mix-with-inout](mix-with-inout.kav) | mix | positive | an `inout` parameter beside a default |
| [edges-empty-list-default](edges-empty-list-default.kav) | edges | positive | `[]` as a default |
| [misuse-default-reads-a-later-parameter](misuse-default-reads-a-later-parameter.kav) | misuse | negative | a default reads a parameter after it |
| [fails-default-worked-out-when-left-out](fails-default-worked-out-when-left-out.kav) | fails | failure | given by name, the default isn't worked out; left out, it reads past the end of an empty list and panics |
| [recipes-build-a-link](recipes-build-a-link.kav) | recipes | positive | a link with a default host and scheme |
| [stages-literal-by-name-breaks-a-require](stages-literal-by-name-breaks-a-require.kav) | stages | negative | `people: 0` given by name is a known argument, so the broken require is found when compiling |
| [layout-calls.matrix.toml](layout-calls.matrix.toml) | layout | positive; matrix, pairwise | 0, 1, 2 and 9 arguments, by position, by name reversed and mixed, × every type × 14 call layouts: one a line with and without a trailing comma, breaks before and after `:`, comments, blank lines, leading commas, a break between the name and `(`, tabs |
| [layout-calls-limits.matrix.toml](layout-calls-limits.matrix.toml) | layout | positive; matrix, pairwise | the smallest, a typical and the largest value of each whole-number and sized type, by position, by name, reversed, mixed, defaults left out, × 5 layouts |

How each call is written, positional, named, reversed and with defaults left out, is the matrix [fn/inputs-calls.matrix.toml](../fn/inputs-calls.matrix.toml).

Already covered by the conformance tests, so not written again: [named-arguments-and-defaults](../../../conformance/03-functions/named-arguments-and-defaults.kav), [named-arguments-go-in-any-order](../../../conformance/03-functions/named-arguments-go-in-any-order.kav), [positional-arguments-come-first](../../../conformance/03-functions/positional-arguments-come-first.kav), [an-argument-is-given-once](../../../conformance/03-functions/an-argument-is-given-once.kav), [an-argument-named-twice-is-an-error](../../../conformance/03-functions/an-argument-named-twice-is-an-error.kav), [unknown-argument-names-are-an-error](../../../conformance/03-functions/unknown-argument-names-are-an-error.kav), [a-parameter-without-a-default-must-be-given](../../../conformance/03-functions/a-parameter-without-a-default-must-be-given.kav), [a-default-has-the-parameters-type](../../../conformance/03-functions/a-default-has-the-parameters-type.kav) and [a-default-may-read-earlier-parameters](../../../conformance/03-functions/a-default-may-read-earlier-parameters.kav).
