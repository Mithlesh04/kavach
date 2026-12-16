# require

`require condition`, after a function's signature, says what the caller must make true. A false one is a panic: `contract failed: require …`, and the caller has the bug. A call the compiler knows always breaks it is a compile error. Spec [7.1](../../../../docs/spec/07-contracts.md#71-require-what-the-caller-must-ensure), [7.4](../../../../docs/spec/07-contracts.md#74-how-contracts-are-checked), [7.7](../../../../docs/spec/07-contracts.md#77-a-call-that-always-breaks-a-contract).

| Case | Category | Check | About |
|---|---|---|---|
| [basic-holds](basic-holds.kav) | basic | positive | a require that holds |
| [forms.cases.toml](forms.cases.toml) | forms | positive, 6 rows | one line, two lines, `and`, `not`, `all` and `any` with a lambda |
| [inputs.cases.toml](inputs.cases.toml) | inputs | positive, 9 rows | a require reads one parameter, two, a field, a method of a field, a module constant, a pure function, arithmetic, a chained comparison, text |
| [types.matrix.toml](types.matrix.toml) | types | positive, matrix, pairwise | two parameters of every type in values.toml compared with `>=` and `<=` |
| [nest.cases.toml](nest.cases.toml) | nest | positive, 5 rows | a function with a require calls another, a require calls a function with its own, methods, a lambda given to `map`, recursion |
| [chain.cases.toml](chain.cases.toml) | chain | positive, 5 rows | `trim` then `len` or `upper`, `filter` then `len`, `map` then `sum`, two chains joined with `and` |
| [places-on-a-method](places-on-a-method.kav) | places | failure | a method's require reads `self` and panics when false |
| [places-in-an-extend-block](places-in-an-extend-block.kav) | places | positive | a require on a method added by `extend` |
| [places-on-a-generic-function](places-on-a-generic-function.kav) | places | positive | a generic function called with two types |
| [mix-broken-on-a-later-round](mix-broken-on-a-later-round.kav) | mix | failure | checked on every call of a loop |
| [misuse-result-is-only-for-ensure](misuse-result-is-only-for-ensure.kav) | misuse | negative | `result` in a require |
| [misuse-a-known-range-breaks-it](misuse-a-known-range-breaks-it.kav) | misuse | negative | a range of known numbers breaks it |
| [misuse-place-in-a-body](misuse-place-in-a-body.kav) | misuse | negative | a require in a function's body (`contract`, 7.8) |
| [misuse-place-in-a-method-body](misuse-place-in-a-method-body.kav) | misuse | negative | a require in a method's body |
| [misuse-place-in-a-lambda](misuse-place-in-a-lambda.kav) | misuse | negative | a require in a lambda's block; fix: `assert` |
| [misuse-place-before-the-error](misuse-place-before-the-error.kav) | misuse | negative | a require before `!` |
| [misuse-place-before-uses](misuse-place-before-uses.kav) | misuse | negative | a require before `uses` |
| [misuse-place-after-an-example](misuse-place-after-an-example.kav) | misuse | negative | a require after an `example` |
| [edges-floats-near-zero](edges-floats-near-zero.kav) | edges | positive | a require on a Float |
| [recipes-split-a-bill](recipes-split-a-bill.kav) | recipes | positive | split a bill evenly, rounded up |
| [require-failure-panics](../../../conformance/07-contracts/require-failure-panics.kav) | fails | conformance | a false require panics with its text |
| [a-call-that-always-breaks-a-require](../../../conformance/07-contracts/a-call-that-always-breaks-a-require.kav) | misuse | conformance | a known argument breaks it |
| [contracts-must-be-pure](../../../conformance/07-contracts/contracts-must-be-pure.kav) | misuse | conformance | a require that uses a capability |
| [a-contract-reads-module-constants](../../../conformance/07-contracts/a-contract-reads-module-constants.kav) | places | conformance | a require reads module constants |
| [contracts-call-function-values-that-use-nothing](../../../conformance/07-contracts/contracts-call-function-values-that-use-nothing.kav) | mix | conformance | a require calls a function value that uses nothing |
| [../catch/fails-does-not-catch-a-panic](../catch/fails-does-not-catch-a-panic.kav) | mix | failure | catch doesn't stop a failed require |
| [stages-literal-default-left-out](stages-literal-default-left-out.kav) | stages | negative | a literal default the call leaves out is known, so it breaks the require while compiling |
| [stages-test-finds-a-broken-inner-require](stages-test-finds-a-broken-inner-require.kav) | stages | positive; failure under test | main's values keep a called function's require; `kavach test` finds `-1`, which breaks it |
| n/a | layout | | made by the tool from other cases |
| [mix-combo-kinds-of-functions.cases.toml](mix-combo-kinds-of-functions.cases.toml) | mix | positive, 7 rows | a function of a type, a method extend adds to a union, an interface method, a left-out default, an optional parameter, a function that can fail, a function with `uses` |
| [mix-combo-broken-at-depth.cases.toml](mix-combo-broken-at-depth.cases.toml) | mix | failure, 6 rows | a value worked out while running breaks it 1, 2, 3 and 5 calls deep, in a lambda and in a method; `kavach test` fails where a caller passes values on unchecked |
| [mix-combo-broken-in-a-task](mix-combo-broken-in-a-task.kav) | mix | positive, panic in a task | broken in a spawned task, `wait` gives `panicked: …`; a task under `within` |
| [mix-combo-broken-in-a-nested-task](mix-combo-broken-in-a-nested-task.kav) | mix | positive, panic in a task | broken in a task spawned by a task; `try` passes the error on |
| [mix-combo-broken-in-recursion](mix-combo-broken-in-recursion.kav) | mix | failure | a recursion's last step breaks it; the panic points at the require's line, and `kavach run` lists the calls |
| [mix-combo-with-a-capability](mix-combo-with-a-capability.kav) | mix | positive | on a function that uses `Random`, with an ensure |
| [edges-combo-type-limits.cases.toml](edges-combo-type-limits.cases.toml) | edges | positive, rows from values.toml | from the smallest to the largest value of each sized number type, at both ends |
| [edges-combo-one-past-a-known-max.cases.toml](edges-combo-one-past-a-known-max.cases.toml) | edges | negative, rows from values.toml | below the largest value, given the largest as a literal |
| [edges-combo-one-past-the-min-at-run.cases.toml](edges-combo-one-past-the-min-at-run.cases.toml) | edges | failure, rows from values.toml | above the smallest value, given the smallest through a parameter |
| [stages-combo-a-known-argument-breaks-the-second-part](stages-combo-a-known-argument-breaks-the-second-part.kav) | stages | negative | a known argument breaks the second part of an `and` |
| [stages-combo-the-same-value-through-a-parameter](stages-combo-the-same-value-through-a-parameter.kav) | stages | failure; failure under test | the same value through a parameter panics with the whole contract |
| [stages-release-leaves-out-a-private-one](stages-release-leaves-out-a-private-one.kav) | stages | positive | `kavach build --release` checks a `pub` function's require and leaves out a private one's |
| [misuse-combo-a-number-not-a-condition](misuse-combo-a-number-not-a-condition.kav) | misuse | negative | an `Int` parameter alone as a require |
| [misuse-on-a-method-with-no-body](misuse-on-a-method-with-no-body.kav) | misuse | negative | on an interface's method with no body |
