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
| [misuse-what-it-may-hold.cases.toml](misuse-what-it-may-hold.cases.toml) | misuse | negative, 4 rows | reads one below it, reads itself, holds a stream or a `Shared` |
| [recipes-coupon-codes](recipes-coupon-codes.kav) | recipes | positive | A module constant holds the coupon codes and their percents, and a function reads it. |
| [stages-known-call-breaks-require](stages-known-call-breaks-require.kav) | stages | negative | A module constant from a call whose known argument breaks the function's require is a compile error, not a panic before main starts. |
| [conformance: module-constant-panics-before-main](../../../conformance/01-basics/module-constant-panics-before-main.kav) | stages | conformance | a module constant worked out while running that panics stops the program before `main`; already a conformance test, linked, not copied |
| [conformance: an-unread-module-constant-is-left-out](../../../conformance/01-basics/an-unread-module-constant-is-left-out.kav) | stages | conformance | a module constant nothing reads is never worked out, so its panic never happens; already a conformance test, linked, not copied |
| [inputs.cases.toml](inputs.cases.toml) | inputs | positive, 10 rows | a value from a call, an `if` and a `match` over constants, a template of constants, a lambda, a dict, a record, a call with `catch`, a method of a constant, a tuple |
| [types.matrix.toml](types.matrix.toml) | types | positive; matrix, pairwise | every type of values.toml, typed, as an optional, in a list, marked `pub`, read by a function |
| [nest.cases.toml](nest.cases.toml) | nest | positive, 5 rows | three constants deep, a list of records holding lists, a dict of lists, read in a lambda in a loop, a function constant reading a constant |
| [chain.cases.toml](chain.cases.toml) | chain | positive, 4 rows | made by `split` and `sort`, by `filter` and `map`; read then chained; a function constant in a chain |
| [edges.cases.toml](edges.cases.toml) | edges | positive, 7 rows | the largest `Int`, the smallest `Int8`, empty text, an empty list and dict, Unicode, a `_` name never read |
| [edges-a-lambda-reads-one-below](edges-a-lambda-reads-one-below.kav) | edges | positive | a lambda in it may name one below |
| [fails.cases.toml](fails.cases.toml) | fails | failure, 4 rows | an index past the end, a division by zero, an overflow and `panic` in a constant's call stop the program before `main` |
| n/a | layout | | made by the tool from the cases above; a value broken after an operator follows 1.1 as any expression does |
