# ensure

`ensure condition` says what a function promises; `result` is its return value, and parameters are their values from before the call (an `inout` one its new value). It is checked only when the function succeeds. A false one is a panic: `contract failed: ensure …`. Spec [7.2](../../../../docs/spec/07-contracts.md#72-ensure-what-the-function-promises), [7.4](../../../../docs/spec/07-contracts.md#74-how-contracts-are-checked), [7.5](../../../../docs/spec/07-contracts.md#75-contracts-must-be-pure).

| Case | Category | Check | About |
|---|---|---|---|
| [basic-holds](basic-holds.kav) | basic | positive | an ensure that holds |
| [forms.cases.toml](forms.cases.toml) | forms | positive, 4 rows | one line, two lines, `and`, after a require |
| [forms-an-inout-parameter-after-the-call](forms-an-inout-parameter-after-the-call.kav) | forms | positive | ensure sees an `inout` parameter's new value |
| [inputs.cases.toml](inputs.cases.toml) | inputs | positive, 10 rows | `result` alone, with a parameter, a field, a method, a module constant, a pure function, tuple fields, a list parameter, two parameters, a literal |
| [types.matrix.toml](types.matrix.toml) | types | positive; matrix, pairwise | every type of values.toml but the floats × a plain, optional, list and generic `result` |
| [nest.cases.toml](nest.cases.toml) | nest | positive, 7 rows | an if, a match, `and` `or` `not`, a call in a call, `??`, `?.`, a lambda in a lambda |
| [chain.cases.toml](chain.cases.toml) | chain | positive, 5 rows | `trim` then `len`, `map` then `sum`, `split`, `keys`, `filter` on `result` |
| [places-on-a-method](places-on-a-method.kav) | places | failure | a method's ensure compares result with `self` |
| [places-on-a-generic-function](places-on-a-generic-function.kav) | places | positive | a lambda in an ensure reads `result` |
| [mix-inout-in-a-loop](mix-inout-in-a-loop.kav) | mix | failure | checked after each call of a loop |
| [misuse-calls-a-function-that-prints](misuse-calls-a-function-that-prints.kav) | misuse | negative | an ensure that uses a capability |
| [misuse-place-in-a-body](misuse-place-in-a-body.kav) | misuse | negative | an ensure in a function's body (`contract`, 7.8) |
| [misuse-place-in-a-lambda](misuse-place-in-a-lambda.kav) | misuse | negative | an ensure in a lambda's block; fix: `assert` |
| [misuse-place-before-the-error](misuse-place-before-the-error.kav) | misuse | negative | an ensure before `!` |
| [misuse-place-before-uses](misuse-place-before-uses.kav) | misuse | negative | an ensure before `uses` (7.8's example) |
| [misuse-place-after-an-example](misuse-place-after-an-example.kav) | misuse | negative | an ensure after an `example` |
| [edges-a-bool-result](edges-a-bool-result.kav) | edges | positive | a Bool `result` |
| [recipes-discount-never-raises-a-price](recipes-discount-never-raises-a-price.kav) | recipes | positive | a discount promises a price from zero to the old price |
| [ensure-failure-panics](../../../conformance/07-contracts/ensure-failure-panics.kav) | fails | conformance | a false ensure panics with its text |
| [ensure-sees-values-before-the-call](../../../conformance/07-contracts/ensure-sees-values-before-the-call.kav) | forms | conformance | parameters hold their values from before the call |
| [ensure-skipped-on-error](../../../conformance/07-contracts/ensure-skipped-on-error.kav) | mix | conformance | not checked when the function fails |
| [a-result-that-always-breaks-an-ensure](../../../conformance/07-contracts/a-result-that-always-breaks-an-ensure.kav) | misuse | conformance | a known result breaks it |
| [a-contract-cannot-read-a-name-of-the-body](../../../conformance/07-contracts/a-contract-cannot-read-a-name-of-the-body.kav) | misuse | conformance | an ensure reads a name of the body |
| [stages-test-finds-a-zero-price](stages-test-finds-a-zero-price.kav) | stages | positive; failure under test | holds for main's price; `kavach test` finds the price 0 |
| n/a | layout | | made by the tool from other cases |
| [mix-combo-kinds-of-functions.cases.toml](mix-combo-kinds-of-functions.cases.toml) | mix | positive, 7 rows | a function of a type, a method extend adds to a union, an interface method on a type with an invariant, a function that fails, an optional result, a function with `uses`, a generic function |
| [mix-combo-before-and-after-each-type.matrix.toml](mix-combo-before-and-after-each-type.matrix.toml) | mix | positive; matrix, pairwise | no `old`: a list and a tuple parameter from before the call, an `inout` one after it, with every type of values.toml but the floats |
| [mix-combo-broken-at-depth.cases.toml](mix-combo-broken-at-depth.cases.toml) | mix | failure, 4 rows | broken from main, 3 calls deep, in a lambda, at the bottom of a recursion |
| [fails-combo-points-at-the-ensure-line](fails-combo-points-at-the-ensure-line.kav) | fails | failure | the panic points at the ensure's own line, and `kavach run` lists the calls |
| [misuse-combo-old-is-not-kavach-syntax](misuse-combo-old-is-not-kavach-syntax.kav) | misuse | negative | `old(total)` in an ensure |
| [misuse-combo-result-in-the-body](misuse-combo-result-in-the-body.kav) | misuse | negative | `result` read in the body |
| [misuse-combo-result-compared-with-text](misuse-combo-result-compared-with-text.kav) | misuse | negative | an `Int` result compared with text |
| [misuse-on-a-capabilitys-method](misuse-on-a-capabilitys-method.kav) | misuse | negative | on a capability's method with no body |
