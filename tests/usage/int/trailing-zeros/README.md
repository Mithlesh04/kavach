# int.trailing_zeros

`x.trailing_zeros()` gives, as an `Int`, how many 0 bits come after `x`'s lowest 1, for whole numbers of a fixed size. For 0 it is the type's width: `UInt8(12).trailing_zeros()` is `2` ([14.2](../../../../docs/spec/14-standard-library/02-built-in-methods.md)).

| Case | Category | Check | About |
|---|---|---|---|
| [basic-flags](basic-flags.kav) | basic | positive | 0b1011_0000 has 4 |
| [conformance: number-even-odd-and-bit-counts](../../../conformance/14-standard-library/number-even-odd-and-bit-counts.kav) | basic | conformance | already a conformance test, linked, not copied |
| n/a | forms | | one form: the method |
| n/a | layout | | made by the tool from the other cases |
| [inputs-call-result](inputs-call-result.kav) | inputs | positive | on a call's result |
| [types.cases.toml](types.cases.toml) | types | positive, 8 rows | each whole-number type of a fixed size |
| [nest-lowest-bit](nest-lowest-bit.kav) | nest | positive | inside a shift |
| [chain-then-is-odd](chain-then-is-odd.kav) | chain | positive | then `is_odd` |
| [places-in-a-lambda](places-in-a-lambda.kav) | places | positive | inside `map`'s lambda |
| [mix-with-match](mix-with-match.kav) | mix | positive | tested by a `match` |
| [mix-match-guard.cases.toml](../mix-match-guard.cases.toml) | mix | positive, 1 row | the row `trailing-zeros`: worked out in a `match`, with a guard on the sign |
| [edges.cases.toml](edges.cases.toml) | edges | positive, 8 rows | zero, one, -1, the top bit |
| [misuse-argument](misuse-argument.kav) | misuse | negative | an argument given |
| n/a | fails | | trailing_zeros never fails |
| [recipes-page-aligned](recipes-page-aligned.kav) | recipes | positive | whether an address starts a page |
| [recipes-first-free-slot](recipes-first-free-slot.kav) | recipes | positive | the first free slot from a bit mask |
| [recipes-texture-halvings](recipes-texture-halvings.kav) | recipes | positive | how often a texture halves evenly |
| [stages-same.cases.toml](../stages-same.cases.toml) | stages | positive, 1 row | the row `trailing-zeros`: knowing the value while compiling changes nothing |
