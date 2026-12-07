# std.math.pi

`math.pi` is the constant π as a `Float` ([14.5](../../../../docs/spec/14-standard-library/05-math.md)). It is a value, not a function: it takes nothing.

| Case | Category | Check | About |
|---|---|---|---|
| [basic-quarter-turn](basic-quarter-turn.kav) | basic | positive | pi / 2 |
| n/a | forms | | a constant has one spelling |
| n/a | layout | | made by the tool from the other cases |
| n/a | inputs | | a constant takes no input |
| n/a | types | | a `Float` constant; as a `Float32` it is in edges |
| [nest-circle-area](nest-circle-area.kav) | nest | positive | pi inside a circle's area |
| [chain-fract](chain-fract.kav) | chain | positive | pi, then fract |
| [places-module-constant](places-module-constant.kav) | places | positive | pi in a module constant |
| [mix-record-method](mix-record-method.kav) | mix | positive | pi in a record's method |
| [edges-as-float32](edges-as-float32.kav) | edges | positive | pi as a Float32 |
| [misuse-float32-without-conversion](misuse-float32-without-conversion.kav) | misuse | negative | a Float given to a Float32 |
| n/a | fails | | reading a constant can't fail |
| [recipes-pizza-value](recipes-pizza-value.kav) | recipes | positive | which pizza costs less per square centimetre |
| n/a | stages |  | a constant has no input to be known or not; in a module constant it is the same value (places) |
| [conformance: math-constants-are-full-precision-floats](../../../conformance/14-standard-library/math-constants-are-full-precision-floats.kav) | basic | conformance | already a conformance test, linked, not copied |
| [conformance: math-functions](../../../conformance/14-standard-library/math-functions.kav) | basic | conformance | already a conformance test, linked, not copied |
