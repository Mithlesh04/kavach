# std.math.perm

`math.perm(n, k)` is, for `Int`s not below 0, the ways to choose `k` of `n` things in order, as an `Int?`: 0 when `k` is above `n`, and `none` when the result doesn't fit in `Int`. A negative `n` or `k` breaks a contract ([14.5](../../../../docs/spec/14-standard-library/05-math.md)).

| Case | Category | Check | About |
|---|---|---|---|
| [basic-podium](basic-podium.kav) | basic | positive | 3 of 8 in order |
| n/a | forms | | one form, `math.perm(n, k)`: std.math has no method form of it |
| n/a | layout | | made by the tool from the other cases |
| [inputs-call-results](inputs-call-results.kav) | inputs | positive | a call's result |
| n/a | types | | `Int`s only, giving an `Int?`: both are in edges |
| [nest-in-quotient](nest-in-quotient.kav) | nest | positive | perm / k! |
| [chain-or-default](chain-or-default.kav) | chain | positive | perm, ??, then min |
| [places-in-a-lambda](places-in-a-lambda.kav) | places | positive | perm inside a lambda |
| [mix-while-none](mix-while-none.kav) | mix | positive | perm compared with none in a while loop |
| [mix-int-optional.cases.toml](../mix-int-optional.cases.toml) | mix | positive, 1 row | the row `perm`: its `Int?` matched with a `none` arm, and read through `?.` and `??` |
| [mix-int-fail-catch.cases.toml](../mix-int-fail-catch.cases.toml) | mix | positive, 1 row | the row `perm`: in a `! Error` function that fails before a contract would break, caught with a fallback |
| [mix-int-spawn-wait.cases.toml](../mix-int-spawn-wait.cases.toml) | mix | positive, 1 row | the row `perm`: in two spawned tasks, waited for in order |
| [mix-int-module-constant-example.cases.toml](../mix-int-module-constant-example.cases.toml) | mix | positive, 1 row | the row `perm`: in a function with `require` and an `example` that reads a module constant |
| [mix-int-lambda-closure.cases.toml](../mix-int-lambda-closure.cases.toml) | mix | positive, 1 row | the row `perm`: in a lambda that keeps a copy of a local, given to `map` |
| [mix-int-record-dict.cases.toml](../mix-int-record-dict.cases.toml) | mix | positive, 1 row | the row `perm`: in a record's method, its results stored in a dict |
| [edges.cases.toml](edges.cases.toml) | edges | positive, 5 rows | 1, 0 of 0, k past n, all of 10, past Int |
| [misuse-float-arguments](misuse-float-arguments.kav) | misuse | negative | Float arguments |
| [fails-negative.cases.toml](fails-negative.cases.toml) | fails | failure, 2 rows | a negative n or k |
| [recipes-race-podium](recipes-race-podium.kav) | recipes | positive | podiums of a race of 12 |
| [recipes-codes-without-repeats](recipes-codes-without-repeats.kav) | recipes | positive | codes with no repeated symbol |
| [recipes-talk-schedules](recipes-talk-schedules.kav) | recipes | positive | schedules for a conference track |
| [stages-known.cases.toml](../stages-known.cases.toml) | stages | negative, 2 rows | negative values known while compiling break the contract: a compile error (7.7) |
| [stages-running.cases.toml](../stages-running.cases.toml) | stages | failure, 2 rows | the same values through parameters: a panic |
| [stages-same.cases.toml](../stages-same.cases.toml) | stages | positive, 1 row | in a module constant and through parameters, the same value |
| [conformance: math-isqrt-comb-and-perm](../../../conformance/14-standard-library/math-isqrt-comb-and-perm.kav) | basic | conformance | already a conformance test, linked, not copied |
| [conformance: math-comb-and-perm-past-int-are-none](../../../conformance/14-standard-library/math-comb-and-perm-past-int-are-none.kav) | basic | conformance | already a conformance test, linked, not copied |
