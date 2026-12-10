# int.bit_and

`x.bit_and(y)` is the method of the `BitAnd` interface that whole numbers meet as they are: the same as `x & y`, the bits set in both: `12.bit_and(10)` is `8` ([2.16](../../../../docs/spec/02-types/16-operators.md)). `Bool` meets it too, as `and`; that is the `bool` group's item.

| Case | Category | Check | About |
|---|---|---|---|
| [basic-read-flag](basic-read-flag.kav) | basic | positive | one flag kept |
| [forms-operator](forms-operator.kav) | forms | positive | the method and `&` agree |
| n/a | layout | | made by the tool; no line break changes a call's meaning |
| [inputs-call-result](inputs-call-result.kav) | inputs | positive | a mask from a call |
| [types-generic-bound](types-generic-bound.kav) | types | positive | `&` on a `T: BitAnd` given `UInt16`s |
| [nest-in-comparison](nest-in-comparison.kav) | nest | positive | compared with 0 |
| [chain-then-count-ones](chain-then-count-ones.kav) | chain | positive | then `count_ones` |
| [places-in-lambda](places-in-lambda.kav) | places | positive | inside a filter's lambda |
| [mix-for-loop](mix-for-loop.kav) | mix | positive | in a `for` loop with `if` |
| [mix-match-guard.cases.toml](../mix-match-guard.cases.toml) | mix | positive, 1 row | the row `bit-and`: worked out in a `match`, with a guard on the sign |
| [edges.cases.toml](edges.cases.toml) | edges | positive, 5 rows | with 0, with -1, all bits set |
| [misuse-float](misuse-float.kav) | misuse | negative | on a `Float` |
| n/a | fails | | bit_and never fails |
| [recipes-file-mode](recipes-file-mode.kav) | recipes | positive | whether a file mode lets its owner write |
| [recipes-file-rights](recipes-file-rights.kav) | recipes | positive | file modes shown as rwx |
| [recipes-same-subnet](recipes-same-subnet.kav) | recipes | positive | which hosts share a subnet |
| [stages-same.cases.toml](../stages-same.cases.toml) | stages | positive, 1 row | the row `bit-and`: knowing the value while compiling changes nothing |
| [conformance: bit-operators-in-generic-code](../../../conformance/02-types/bit-operators-in-generic-code.kav) | basic | conformance | already a conformance test, linked, not copied |
