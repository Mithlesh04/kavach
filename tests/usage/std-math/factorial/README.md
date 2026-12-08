# std.math.factorial

`math.factorial(n)` is `n!` for an `Int` from 0 to 20; larger values don't fit in `Int`, and any `n` outside 0 to 20 breaks its `require`: `factorial(-1)` panics ([14.5](../../../../docs/spec/14-standard-library/05-math.md)).

| Case | Category | Check | About |
|---|---|---|---|
| [basic-orders](basic-orders.kav) | basic | positive | 6! is 720 |
| [conformance: math-module](../../../conformance/14-standard-library/math-module.kav) | basic | conformance | already a conformance test, linked, not copied |
| [forms-named-arguments.cases.toml](../forms-named-arguments.cases.toml) | forms | positive, 1 row | the argument by its name, `n:` |
| n/a | layout |  | made by the tool from the other cases |
| [inputs-call-result](inputs-call-result.kav) | inputs | positive | factorial of a call's result |
| n/a | types |  | takes and gives `Int` only; another type is misuse |
| [nest-in-quotient](nest-in-quotient.kav) | nest | positive | factorials in a quotient |
| [chain-is-even](chain-is-even.kav) | chain | positive | factorial, then is_even |
| [places-module-constant.cases.toml](../places-module-constant.cases.toml) | places | positive, 1 row | in a module constant |
| [mix-for-loop.cases.toml](../mix-for-loop.cases.toml) | mix | positive, 1 row | in an `if` inside a `for` loop |
| [edges.cases.toml](edges.cases.toml) | edges | positive, 3 rows | 1, 10, 19 |
| [conformance: math-factorial-stops-at-20](../../../conformance/14-standard-library/math-factorial-stops-at-20.kav) | edges | conformance | already a conformance test, linked, not copied |
| [misuse-float-argument](misuse-float-argument.kav) | misuse | negative | a Float argument |
| [fails-past-twenty](fails-past-twenty.kav) | fails | failure | 21! doesn't fit in Int, which factorial gives, so it panics |
| [recipes-seating](recipes-seating.kav) | recipes | positive | five guests can sit in a row in 5! ways, and round a table in 4! ways |
| [stages-known.cases.toml](../stages-known.cases.toml) | stages | negative, 2 rows | -1 and 21 known while compiling break the contract: a compile error (7.7) |
| [stages-running.cases.toml](../stages-running.cases.toml) | stages | failure, 1 row | the same value through a parameter: a panic |
| [stages-same.cases.toml](../stages-same.cases.toml) | stages | positive, 1 row | in a module constant and through parameters, the same value |
