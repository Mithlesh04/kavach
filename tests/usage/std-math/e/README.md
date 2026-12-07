# std.math.e

`math.e` is Euler's number as a `Float` ([14.5](../../../../docs/spec/14-standard-library/05-math.md)). It is a value, not a function: it takes nothing.

| Case | Category | Check | About |
|---|---|---|---|
| [basic-growth](basic-growth.kav) | basic | positive | e times an amount |
| [conformance: math-constants-are-full-precision-floats](../../../conformance/14-standard-library/math-constants-are-full-precision-floats.kav) | basic | conformance | already a conformance test, linked, not copied |
| [conformance: math-functions](../../../conformance/14-standard-library/math-functions.kav) | basic | conformance | already a conformance test, linked, not copied |
| n/a | forms |  | a constant, written one way |
| n/a | layout |  | made by the tool from the other cases |
| n/a | inputs |  | a constant takes no input |
| n/a | types |  | a `Float`; as a `Float32` in edges-as-float32 |
| [nest-in-ln](nest-in-ln.kav) | nest | positive | e inside ln |
| [chain-fract](chain-fract.kav) | chain | positive | e, then fract |
| [places-module-constant.cases.toml](../places-module-constant.cases.toml) | places | positive, 1 row | in a module constant |
| [mix-for-loop.cases.toml](../mix-for-loop.cases.toml) | mix | positive, 1 row | in an `if` inside a `for` loop |
| [edges-as-float32](edges-as-float32.kav) | edges | positive | e as a Float32 |
| [misuse-assign](misuse-assign.kav) | misuse | negative | e can't be changed |
| n/a | fails |  | a constant can't fail |
| [recipes-continuous-interest](recipes-continuous-interest.kav) | recipes | positive | 1000 grown at 5% a year, added continuously, for 10 years is 1000 * e ** 0.5 |
| n/a | stages |  | a constant has no input to be known or not; in a module constant it is the same value (places) |
