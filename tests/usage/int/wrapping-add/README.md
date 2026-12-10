# int.wrapping_add

`x.wrapping_add(y)` adds two whole numbers of one type and wraps around at the type's width instead of panicking, as a hardware register does ([5.6](../../../../docs/spec/05-errors.md), [2.1](../../../../docs/spec/02-types/01-built-in-types.md)). A range has no wrapping: `wrapping_add` on one is a compile error.

| Case | Category | Check | About |
|---|---|---|---|
| [basic-counter](basic-counter.kav) | basic | positive | 255 + 1 wraps to 0 |
| [conformance: wrapping-add](../../../conformance/05-errors/wrapping-add.kav) | basic | conformance | already a conformance test, linked, not copied |
| [conformance: a-uint-of-12-bits-wraps-when-asked](../../../conformance/02-types/a-uint-of-12-bits-wraps-when-asked.kav) | basic | conformance | already a conformance test, linked, not copied |
| n/a | forms | | one form: the method |
| n/a | layout | | made by the tool from the other cases |
| [inputs-loop-variable](inputs-loop-variable.kav) | inputs | positive | a checksum built in a loop |
| [types.cases.toml](types.cases.toml) | types | positive, 10 rows | each whole-number type with bits |
| [nest-in-remainder](nest-in-remainder.kav) | nest | positive | inside `%` |
| [chain-twice](chain-twice.kav) | chain | positive | wrapping twice |
| [places-in-a-lambda](places-in-a-lambda.kav) | places | positive | inside `map`'s lambda |
| [mix-with-while](mix-with-while.kav) | mix | positive | stepped in a `while` loop |
| [mix-match-guard.cases.toml](../mix-match-guard.cases.toml) | mix | positive, 1 row | the row `wrapping-add`: worked out in a `match`, with a guard on the sign |
| [edges.cases.toml](edges.cases.toml) | edges | positive, 8 rows | each width's largest and smallest, 128 bits |
| [misuse-other-type](misuse-other-type.kav) | misuse | negative | an `Int` step for a `UInt8` |
| [conformance: wrapping-on-a-range-is-an-error](../../../conformance/02-types/wrapping-on-a-range-is-an-error.kav) | misuse | conformance | already a conformance test, linked, not copied |
| n/a | fails | | wrapping_add never panics |
| [recipes-packet-sequence](recipes-packet-sequence.kav) | recipes | positive | a sequence number that starts again after 65535 |
| [recipes-byte-checksum](recipes-byte-checksum.kav) | recipes | positive | an 8-bit checksum that wraps |
| [recipes-ticket-numbers](recipes-ticket-numbers.kav) | recipes | positive | ticket numbers that wrap at 255 |
| [stages-same.cases.toml](../stages-same.cases.toml) | stages | positive, 1 row | the row `wrapping-add`: knowing the value while compiling changes nothing |
