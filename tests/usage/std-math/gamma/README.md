# std.math.gamma

`math.gamma(x)` is the gamma function, `(x - 1)!` for a whole `x`, for `Float` or `Float32`, in the same type: `gamma(5.0)` is `24.0`. At a zero it is infinity with the zero's sign, at a negative whole number `NaN`, and above about 171.6 infinity. It is within a few units in the last place, and for the CPU only ([14.5](../../../../docs/spec/14-standard-library/05-math.md)).

| Case | Category | Check | About |
|---|---|---|---|
| [basic-factorial-of-four](basic-factorial-of-four.kav) | basic | positive | gamma(5.0) is 24.0 |
| [conformance: math-logs-and-exponents](../../../conformance/14-standard-library/math-logs-and-exponents.kav) | basic | conformance | already a conformance test, linked, not copied |
| n/a | forms |  | one argument, written one way; only `abs`, `min`, `max` and `clamp` have a method form too |
| n/a | layout |  | made by the tool from the other cases |
| [inputs-half](inputs-half.kav) | inputs | positive | gamma of 0.5 from a parameter |
| [types-generic-floating.cases.toml](../types-generic-floating.cases.toml) | types | positive, 1 row | in a function generic over `Floating`, for `Float` and `Float32` |
| [nest-in-quotient](nest-in-quotient.kav) | nest | positive | two gammas in a quotient |
| [chain-is-infinite](chain-is-infinite.kav) | chain | positive | gamma, then is_infinite |
| [places-module-constant.cases.toml](../places-module-constant.cases.toml) | places | positive, 1 row | in a module constant |
| [mix-for-loop.cases.toml](../mix-for-loop.cases.toml) | mix | positive, 1 row | in an `if` inside a `for` loop |
| [edges.cases.toml](edges.cases.toml) | edges | positive, 8 rows | 1, 2, negative whole numbers, overflow, Float32 zeros |
| [conformance: math-gamma-at-zeros-and-negative-whole-numbers](../../../conformance/14-standard-library/math-gamma-at-zeros-and-negative-whole-numbers.kav) | edges | conformance | already a conformance test, linked, not copied |
| [misuse-int-factorial](misuse-int-factorial.kav) | misuse | negative | an Int argument |
| n/a | fails |  | a float function never panics: past its domain it gives `NaN` or an infinity, in edges.cases.toml |
| [recipes-unit-ball](recipes-unit-ball.kav) | recipes | positive | the volume of a ball of radius 1 in 2 and 3 dimensions, pi ** (n / 2) / gamma(n / 2 + 1) |
| [stages-same.cases.toml](../stages-same.cases.toml) | stages | positive, 1 row | in a module constant and through parameters, the same value |
