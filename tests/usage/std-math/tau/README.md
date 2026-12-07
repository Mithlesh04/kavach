# std.math.tau

`math.tau` is `2 * pi`, a whole turn in radians, as a `Float` ([14.5](../../../../docs/spec/14-standard-library/05-math.md)). It is a value, not a function: it takes nothing.

| Case | Category | Check | About |
|---|---|---|---|
| [basic-quarter-of-a-turn](basic-quarter-of-a-turn.kav) | basic | positive | tau / 4 |
| n/a | forms | | a constant has one spelling |
| n/a | layout | | made by the tool from the other cases |
| n/a | inputs | | a constant takes no input |
| n/a | types | | a `Float` constant; as a `Float32` it is in edges |
| [nest-in-sin](nest-in-sin.kav) | nest | positive | tau inside sin |
| [chain-min](chain-min.kav) | chain | positive | tau, then min |
| [places-in-a-lambda](places-in-a-lambda.kav) | places | positive | tau inside a lambda |
| [mix-record-method](mix-record-method.kav) | mix | positive | tau in a record's method |
| [edges-as-float32](edges-as-float32.kav) | edges | positive | tau as a Float32 |
| [misuse-without-use](misuse-without-use.kav) | misuse | negative | math without `use std.math` |
| n/a | fails | | reading a constant can't fail |
| [recipes-wheel-distance](recipes-wheel-distance.kav) | recipes | positive | how far a wheel rolls in 100 turns |
| n/a | stages |  | a constant has no input to be known or not; in a module constant it is the same value (places) |
| [conformance: math-tau-inf-and-nan](../../../conformance/14-standard-library/math-tau-inf-and-nan.kav) | edges | conformance | already a conformance test, linked, not copied |
