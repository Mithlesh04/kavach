# int.leading_zeros

`x.leading_zeros()` gives, as an `Int`, how many 0 bits come before `x`'s highest 1, over the type's width, for whole numbers of a fixed size. For 0 it is the width: `UInt8(12).leading_zeros()` is `4` ([14.2](../../../../docs/spec/14-standard-library/02-built-in-methods.md)).

| Case | Category | Check | About |
|---|---|---|---|
| [basic-level](basic-level.kav) | basic | positive | 0b0001_0000 has 3 |
| [conformance: number-even-odd-and-bit-counts](../../../conformance/14-standard-library/number-even-odd-and-bit-counts.kav) | basic | conformance | already a conformance test, linked, not copied |
| n/a | forms | | one form: the method |
| n/a | layout | | made by the tool from the other cases |
| [inputs-expression](inputs-expression.kav) | inputs | positive | on `a \| b` |
| [types.cases.toml](types.cases.toml) | types | positive, 8 rows | 1 at each type's width |
| [nest-bit-length](nest-bit-length.kav) | nest | positive | the bits a number needs |
| [chain-then-max](chain-then-max.kav) | chain | positive | then `max` |
| [places-module-constant](places-module-constant.kav) | places | positive | in a module constant |
| [mix-with-match](mix-with-match.kav) | mix | positive | tested by a `match` |
| [mix-match-guard.cases.toml](../mix-match-guard.cases.toml) | mix | positive, 1 row | the row `leading-zeros`: worked out in a `match`, with a guard on the sign |
| [edges.cases.toml](edges.cases.toml) | edges | positive, 9 rows | zero, one, -1, each type's ends |
| [misuse-float](misuse-float.kav) | misuse | negative | on a `Float` |
| n/a | fails | | leading_zeros never fails |
| [recipes-bits-for-ids](recipes-bits-for-ids.kav) | recipes | positive | the bits an id needs |
| [recipes-buffer-sizes](recipes-buffer-sizes.kav) | recipes | positive | buffers rounded up to a power of two |
| [recipes-file-size-classes](recipes-file-size-classes.kav) | recipes | positive | files sorted into size classes |
| [stages-same.cases.toml](../stages-same.cases.toml) | stages | positive, 1 row | the row `leading-zeros`: knowing the value while compiling changes nothing |
