# std.math.lcm

`math.lcm(a, b)` is the least common multiple of two `Int`s, as an `Int?`: `none` when it doesn't fit in `Int`; `lcm(0, n)` is `0` ([14.5](../../../../docs/spec/14-standard-library/05-math.md)).

| Case | Category | Check | About |
|---|---|---|---|
| [basic-buses-meet](basic-buses-meet.kav) | basic | positive | lcm of 6 and 8 |
| [conformance: math-module](../../../conformance/14-standard-library/math-module.kav) | basic | conformance | already a conformance test, linked, not copied |
| [forms-named-arguments.cases.toml](../forms-named-arguments.cases.toml) | forms | positive, 1 row | named arguments |
| n/a | layout |  | made by the tool from the other cases |
| [inputs-call-results](inputs-call-results.kav) | inputs | positive | call results |
| n/a | types |  | takes and gives `Int` only; another type is misuse |
| [nest-in-lcm](nest-in-lcm.kav) | nest | positive | lcm inside lcm |
| [chain-or-default](chain-or-default.kav) | chain | positive | lcm, ??, then is_even |
| [places-module-constant.cases.toml](../places-module-constant.cases.toml) | places | positive, 1 row | in a module constant |
| [mix-for-loop.cases.toml](../mix-for-loop.cases.toml) | mix | positive, 1 row | in an `if` inside a `for` loop |
| [mix-int-optional.cases.toml](../mix-int-optional.cases.toml) | mix | positive, 1 row | the row `lcm`: its `Int?` matched with a `none` arm, and read through `?.` and `??` |
| [mix-int-fail-catch.cases.toml](../mix-int-fail-catch.cases.toml) | mix | positive, 1 row | the row `lcm`: in a `! Error` function that fails before a contract would break, caught with a fallback |
| [mix-int-spawn-wait.cases.toml](../mix-int-spawn-wait.cases.toml) | mix | positive, 1 row | the row `lcm`: in two spawned tasks, waited for in order |
| [mix-int-module-constant-example.cases.toml](../mix-int-module-constant-example.cases.toml) | mix | positive, 1 row | the row `lcm`: in a function with `require` and an `example` that reads a module constant |
| [mix-int-lambda-closure.cases.toml](../mix-int-lambda-closure.cases.toml) | mix | positive, 1 row | the row `lcm`: in a lambda that keeps a copy of a local, given to `map` |
| [mix-int-record-dict.cases.toml](../mix-int-record-dict.cases.toml) | mix | positive, 1 row | the row `lcm`: in a record's method, its results stored in a dict |
| [edges.cases.toml](edges.cases.toml) | edges | positive, 6 rows | ones, equal, a divisor, just fits, past Int, zero |
| [misuse-optional-as-int](misuse-optional-as-int.kav) | misuse | negative | the optional used as an Int |
| n/a | fails |  | a result past `Int` is `none`, in edges.cases.toml, not a failure |
| [recipes-jobs-meet](recipes-jobs-meet.kav) | recipes | positive | jobs run every few minutes meet when their least common multiple comes round; none when it doesn't fit in Int |
| [recipes-add-fractions](recipes-add-fractions.kav) | recipes | positive | fractions added over a common denominator |
| [recipes-blinking-lights](recipes-blinking-lights.kav) | recipes | positive | when blinking lights flash together |
| [stages-same.cases.toml](../stages-same.cases.toml) | stages | positive, 1 row | in a module constant and through parameters, the same value |
