# std.math.inf

`math.inf` is infinity as a `Float`; `-math.inf` is minus infinity ([14.5](../../../../docs/spec/14-standard-library/05-math.md)). It is the same value as the literal `infinity` (1.7), and prints as `inf`.

| Case | Category | Check | About |
|---|---|---|---|
| [basic-running-minimum](basic-running-minimum.kav) | basic | positive | the start of a search for the smallest |
| [forms-literal](forms-literal.kav) | forms | positive | math.inf is the same value as the literal infinity, and -math.inf as -infinity |
| n/a | layout |  | made by the tool from the other cases |
| n/a | inputs |  | a constant takes no input |
| n/a | types |  | a `Float`; as a `Float32` in edges.cases.toml |
| [nest-in-max](nest-in-max.kav) | nest | positive | -inf inside math.max |
| [chain-is-finite](chain-is-finite.kav) | chain | positive | inf, then is_finite |
| [places-module-constant.cases.toml](../places-module-constant.cases.toml) | places | positive, 1 row | in a module constant |
| [mix-for-loop.cases.toml](../mix-for-loop.cases.toml) | mix | positive, 1 row | in an `if` inside a `for` loop |
| [mix-optional-default](mix-optional-default.kav) | mix | positive | a missing optional distance becomes infinity through `??` |
| [edges.cases.toml](edges.cases.toml) | edges | positive, 10 rows | arithmetic with infinity |
| [conformance: math-tau-inf-and-nan](../../../conformance/14-standard-library/math-tau-inf-and-nan.kav) | edges | conformance | already a conformance test, linked, not copied |
| [misuse-whole-number](misuse-whole-number.kav) | misuse | negative | inf given to an Int |
| n/a | fails |  | a constant can't fail |
| [recipes-nearest-store](recipes-nearest-store.kav) | recipes | positive | the nearest store, where infinity marks a store out of reach and stays when none is in reach |
| [recipes-shortest-routes](recipes-shortest-routes.kav) | recipes | positive | shortest routes, unreached cities at inf |
| [recipes-fastest-lap](recipes-fastest-lap.kav) | recipes | positive | each driver's best lap |
| n/a | stages |  | a constant has no input to be known or not; in a module constant it is the same value (places) |
