# int.count_ones

`x.count_ones()` gives, as an `Int`, how many of `x`'s bits are 1, over the type's width and in two's complement for a negative `x`, for whole numbers of a fixed size: `(-1).count_ones()` is `64` ([14.2](../../../../docs/spec/14-standard-library/02-built-in-methods.md)).

| Case | Category | Check | About |
|---|---|---|---|
| [basic-flags](basic-flags.kav) | basic | positive | three flags set |
| n/a | forms | | one form: a method; `std.math` has no function for it |
| n/a | layout | | made by the tool; no line break changes a call's meaning |
| [inputs-call-result](inputs-call-result.kav) | inputs | positive | on a call's result |
| [types-bits-n.cases.toml](../types-bits-n.cases.toml) | types | positive, 1 row | the row `count-ones-UInt-bits-12` (and `-minus-one-`): `Int<bits: n>` and `UInt<bits: n>` take it, over their width; the fixed-size types are rows of the edges table |
| [nest-in-subtraction](nest-in-subtraction.kav) | nest | positive | inside a subtraction |
| [chain-parity](chain-parity.kav) | chain | positive | then `is_odd` |
| [places-in-lambda](places-in-lambda.kav) | places | positive | inside a lambda |
| [mix-for-loop](mix-for-loop.kav) | mix | positive | in a `for` loop with `if` |
| [mix-match-guard.cases.toml](../mix-match-guard.cases.toml) | mix | positive, 1 row | the row `count-ones`: worked out in a `match`, with a guard on the sign |
| [edges.cases.toml](edges.cases.toml) | edges | positive, 8 rows | zero, -1, each type's ends |
| [misuse-bigint](misuse-bigint.kav) | misuse | negative | on a `BigInt` |
| n/a | fails | | count_ones never fails |
| [recipes-bit-errors](recipes-bit-errors.kav) | recipes | positive | how many bits a transfer flipped |
| [recipes-work-days](recipes-work-days.kav) | recipes | positive | working days counted from a bit mask |
| [recipes-bits-that-differ](recipes-bits-that-differ.kav) | recipes | positive | bits that differ between two codes |
| [stages-same.cases.toml](../stages-same.cases.toml) | stages | positive, 1 row | the row `count-ones`: knowing the value while compiling changes nothing |
| [conformance: number-even-odd-and-bit-counts](../../../conformance/14-standard-library/number-even-odd-and-bit-counts.kav) | basic | conformance | already a conformance test, linked, not copied |
