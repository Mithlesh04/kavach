# example

`example call == value`, or any Bool expression using the call, or `example call fails error`, shows one concrete call after a function's contracts. `kavach test` checks every example; the cases here run with it. Spec [7.6](../../../../docs/spec/07-contracts.md#76-example-a-concrete-case), [11.7](../../../../docs/spec/11-testing/07-the-test-report.md).

| Case | Category | Check | About |
|---|---|---|---|
| [basic-equal-value](basic-equal-value.kav) | basic | positive | one call and its value |
| [forms-any-bool-expression](forms-any-bool-expression.kav) | forms | positive | a method call and `!=` instead of `==` |
| [inputs.cases.toml](inputs.cases.toml) | inputs | positive, 12 rows | literals, text, a method result, a record, a list, a named argument, a default left out, a lambda, a tuple, `none`, a dict |
| [types.matrix.toml](types.matrix.toml) | types | positive; matrix, pairwise | every type of values.toml × a function, one giving a list, a generic function, a method |
| [nest.cases.toml](nest.cases.toml) | nest | positive, 7 rows | the call in its own argument, `and`, an if, a match, a template, a lambda, a list |
| [chain.cases.toml](chain.cases.toml) | chain | positive, 5 rows | `len`, `split`, `trim` then `lower`, `chars` then `first`, `repeat` then `len` after the call |
| [places-on-a-method-and-in-extend](places-on-a-method-and-in-extend.kav) | places | positive | on a method in a type and in `extend` |
| [places-on-a-generic-function](places-on-a-generic-function.kav) | places | positive | a generic function called with two types |
| [mix-with-require-and-ensure](mix-with-require-and-ensure.kav) | mix | positive | after require and ensure, a field of a call that can fail, and `fails` |
| [misuse-not-a-condition](misuse-not-a-condition.kav) | misuse | negative | a bare call as an example |
| [fails-the-call-fails](fails-the-call-fails.kav) | fails | failure | the call in an `==` example fails |
| [fails-expected-error-but-a-value](fails-expected-error-but-a-value.kav) | fails | failure | a `fails` example whose call succeeds |
| [edges-a-float-result](edges-a-float-result.kav) | edges | positive | exact Float results |
| [recipes-link-slug-from-a-title](recipes-link-slug-from-a-title.kav) | recipes | positive | a link slug made from a title, with two examples |
| [examples-pass](../../../conformance/07-contracts/examples-pass.kav) | forms | conformance | `==` and `fails` examples |
| [wrong-example-fails-tests](../../../conformance/07-contracts/wrong-example-fails-tests.kav) | fails | conformance | a false example |
| [wrong-method-example-fails-tests](../../../conformance/07-contracts/wrong-method-example-fails-tests.kav) | fails | conformance | a false example on a method |
| [examples-see-a-frozen-clock](../../../conformance/07-contracts/examples-see-a-frozen-clock.kav) | edges | conformance | an example reads the frozen clock |
| [what-an-example-calls-is-not-in-its-functions-uses](../../../conformance/07-contracts/what-an-example-calls-is-not-in-its-functions-uses.kav) | misuse | conformance | an example that uses a capability |
| [stages-a-wrong-example-fails-only-under-test](stages-a-wrong-example-fails-only-under-test.kav) | stages | positive; failure under test | examples are left out of `kavach run`, so a wrong one fails only under `kavach test` |
| n/a | layout | | made by the tool from other cases |
