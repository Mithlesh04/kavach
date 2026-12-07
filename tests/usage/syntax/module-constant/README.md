# module-constant

A `const` at the top level of a file is a module constant: every function in the file reads it. It is worked out once, before `main`, and uses no capability.

Spec: [1.13 Module constants](../../../../docs/spec/01-basics/13-module-constants.md). Usage cases written from the spec; the rules themselves are checked in [tests/conformance/01-basics](../../../conformance/01-basics/).

| Case | Category | Check | About |
|---|---|---|---|
| [basic-tax-rate](basic-tax-rate.kav) | basic | positive | A const at the top of the file is read by a function. |
| [forms-computed-by-a-function](forms-computed-by-a-function.kav) | forms | positive | A module constant's value may come from a call of a function declared after it. |
| [forms.cases.toml](forms.cases.toml) | forms | positive, 8 rows | kinds of value a module constant may hold |
| [places-lambda](places-lambda.kav) | places | positive | A lambda reads a module constant. |
| [places-method](places-method.kav) | places | positive | A method of a type reads a module constant. |
| [mix-list-of-records](mix-list-of-records.kav) | mix | positive | A module constant holds a list of records that a loop reads with an if. |
| [misuse-compound-in-function](misuse-compound-in-function.kav) | misuse | negative | A function can't add to a module constant: keep the count in a variable and pass it. |
| [recipes-coupon-codes](recipes-coupon-codes.kav) | recipes | positive | A module constant holds the coupon codes and their percents, and a function reads it. |
| [stages-known-call-breaks-require](stages-known-call-breaks-require.kav) | stages | negative | A module constant from a call whose known argument breaks the function's require is a compile error, not a panic before main starts. |
| [conformance: module-constant-panics-before-main](../../../conformance/01-basics/module-constant-panics-before-main.kav) | stages | conformance | a module constant worked out while running that panics stops the program before `main`; already a conformance test, linked, not copied |
| [conformance: an-unread-module-constant-is-left-out](../../../conformance/01-basics/an-unread-module-constant-is-left-out.kav) | stages | conformance | a module constant nothing reads is never worked out, so its panic never happens; already a conformance test, linked, not copied |
