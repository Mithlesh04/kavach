# recursion

Functions and methods may call themselves, directly or through each other. Tail calls are not guaranteed to be optimized, so recursion that goes too deep runs out of stack: that is a panic that names the function, never a crash. For long loops, use `for` or `while`. Spec [3.8](../../../../docs/spec/03-functions.md#38-recursion), [3.13](../../../../docs/spec/03-functions.md#313-no-limit-on-parameters-and-arguments); generic functions that call themselves, [2.9](../../../../docs/spec/02-types/09-generics.md).

| Case | Category | Check | About |
|---|---|---|---|
| [basic-factorial](basic-factorial.kav) | basic | positive | a factorial |
| [forms-method-on-a-tree](forms-method-on-a-tree.kav) | forms | positive | a method added with `extend` calls itself on each item of a tree |
| [inputs.cases.toml](inputs.cases.toml) | inputs | positive, 8 rows | the call given one less, half, the rest of a list or text, a named argument, a default left out, a field, two smaller values |
| [types.matrix.toml](types.matrix.toml) | types | positive, matrix, pairwise | a list of every type in values.toml, walked by a generic function, a typed one, one that counts an index down |
| [nest.cases.toml](nest.cases.toml) | nest | positive, 6 rows | a call in its own argument (one and two levels), two functions through each other, in a lambda, a `match` arm, a `for` loop inside it |
| [chain.cases.toml](chain.cases.toml) | chain | positive, 4 rows | the result then `sum`, `map` and `join`, a conversion and `len`; its own result chained inside it |
| [places.cases.toml](places.cases.toml) | places | positive, 6 rows | a module constant, a task, a lambda, a loop, a `require`, a template |
| [mix-binary-search](mix-binary-search.kav) | mix | positive | recursion that gives an optional |
| [fails-method-never-stops](fails-method-never-stops.kav) | fails | failure | a method that never stops panics |
| [misuse-lambda-calls-itself](misuse-lambda-calls-itself.kav) | misuse | negative | a lambda can't name the `const` it is stored in |
| [recipes-folder-sizes](recipes-folder-sizes.kav) | recipes | positive | the size of a folder tree |
| [stages-known-argument-never-reaches-the-end](stages-known-argument-never-reaches-the-end.kav) | stages | failure | a literal argument that goes past the stack is no compile error: running it panics, naming the function |
| [stages-a-require-finds-it-when-compiling](stages-a-require-finds-it-when-compiling.kav) | stages | negative | with a `require n >= 0`, the same literal argument is a compile error |
| n/a | layout | | made by the tool from the cases above |
| n/a | edges | | how deep a call may go is the stack's size (3.13), which differs between machines, so no case names a depth |

Already covered by the conformance tests, so not written again: [functions-call-each-other-recursively](../../../conformance/03-functions/functions-call-each-other-recursively.kav), [deep-recursion-runs](../../../conformance/03-functions/deep-recursion-runs.kav), [stack-overflow-panics](../../../conformance/03-functions/stack-overflow-panics.kav), [mutual-recursion-out-of-stack-panics](../../../conformance/03-functions/mutual-recursion-out-of-stack-panics.kav), [recursion-through-a-function-value-out-of-stack-panics](../../../conformance/03-functions/recursion-through-a-function-value-out-of-stack-panics.kav), [recursion-passes-large-arguments](../../../conformance/03-functions/recursion-passes-large-arguments.kav), [generic-functions-call-themselves](../../../conformance/03-functions/generic-functions-call-themselves.kav) and [a-generic-call-whose-types-grow-is-an-error](../../../conformance/02-types/a-generic-call-whose-types-grow-is-an-error.kav).
