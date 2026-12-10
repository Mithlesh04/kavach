# int.bit_or

`x.bit_or(y)` is the method of the `BitOr` interface that whole numbers meet as they are: the same as `x | y`, the bits set in either ([2.16](../../../../docs/spec/02-types/16-operators.md)). `Bool` meets it too, as `or`; that is the `bool` group's item.

| Case | Category | Check | About |
|---|---|---|---|
| [basic-join-flags](basic-join-flags.kav) | basic | positive | 4 and 2 joined |
| [forms-operator](forms-operator.kav) | forms | positive | the method and `\|` agree |
| n/a | layout | | made by the tool; no line break changes a call's meaning |
| [inputs-expression](inputs-expression.kav) | inputs | positive | a shifted value as the argument |
| [types-generic-bound](types-generic-bound.kav) | types | positive | `\|` on a `T: BitOr` given `UInt8`s |
| [nest-in-comparison](nest-in-comparison.kav) | nest | positive | compared with 255 |
| [chain-then-bit-and](chain-then-bit-and.kav) | chain | positive | then `bit_and` |
| [places-module-constant](places-module-constant.kav) | places | positive | in a module constant |
| [mix-for-loop](mix-for-loop.kav) | mix | positive | in a `for` loop |
| [mix-match-guard.cases.toml](../mix-match-guard.cases.toml) | mix | positive, 1 row | the row `bit-or`: worked out in a `match`, with a guard on the sign |
| [edges.cases.toml](edges.cases.toml) | edges | positive, 5 rows | zeros, -1, the top bit, two halves |
| [misuse-mixed-types](misuse-mixed-types.kav) | misuse | negative | a `UInt8` and a `UInt16` |
| n/a | fails | | bit_or never fails |
| [recipes-file-mode](recipes-file-mode.kav) | recipes | positive | a file mode built from three sets of rights |
| [recipes-mode-from-checkboxes](recipes-mode-from-checkboxes.kav) | recipes | positive | a file mode built from ticked rights |
| [recipes-merge-config-layers](recipes-merge-config-layers.kav) | recipes | positive | flags merged from settings layers |
| [stages-same.cases.toml](../stages-same.cases.toml) | stages | positive, 1 row | the row `bit-or`: knowing the value while compiling changes nothing |
| [conformance: bit-operators-in-generic-code](../../../conformance/02-types/bit-operators-in-generic-code.kav) | basic | conformance | already a conformance test, linked, not copied |
