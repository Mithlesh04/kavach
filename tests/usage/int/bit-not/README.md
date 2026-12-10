# int.bit_not

`x.bit_not()` is the method of the `BitNot` interface that whole numbers meet as they are: the same as `~x`, every bit of the type's width flipped ([2.16](../../../../docs/spec/02-types/16-operators.md), [2.1](../../../../docs/spec/02-types/01-built-in-types.md)). `Bool` meets it too, as `not`; that is the `bool` group's item.

| Case | Category | Check | About |
|---|---|---|---|
| [basic-flip-mask](basic-flip-mask.kav) | basic | positive | 0b0000_1111 becomes 240 |
| [forms-operator](forms-operator.kav) | forms | positive | the method and `~` agree |
| n/a | layout | | made by the tool; no line break changes a call's meaning |
| [inputs-call-result](inputs-call-result.kav) | inputs | positive | on a call's result |
| [types-generic-bound](types-generic-bound.kav) | types | positive | `~` on a `T: BitNot`, at two widths |
| [nest-clear-flag](nest-clear-flag.kav) | nest | positive | inside `&`, to clear a flag |
| [chain-twice](chain-twice.kav) | chain | positive | twice gives the value back |
| [places-in-lambda](places-in-lambda.kav) | places | positive | inside a lambda |
| [mix-for-loop](mix-for-loop.kav) | mix | positive | with `&` in a `for` loop |
| [mix-match-guard.cases.toml](../mix-match-guard.cases.toml) | mix | positive, 1 row | the row `bit-not`: worked out in a `match`, with a guard on the sign |
| [edges.cases.toml](edges.cases.toml) | edges | positive, 6 rows | 0, -1, each width's largest |
| [misuse-argument](misuse-argument.kav) | misuse | negative | an argument given |
| n/a | fails | | bit_not never fails |
| [recipes-umask](recipes-umask.kav) | recipes | positive | a umask taken out of a file mode |
| [recipes-switch-features-off](recipes-switch-features-off.kav) | recipes | positive | features switched off with a mask |
| [recipes-invert-an-image](recipes-invert-an-image.kav) | recipes | positive | an image's negative |
| [stages-same.cases.toml](../stages-same.cases.toml) | stages | positive, 1 row | the row `bit-not`: knowing the value while compiling changes nothing |
| [conformance: bit-operators-in-generic-code](../../../conformance/02-types/bit-operators-in-generic-code.kav) | basic | conformance | already a conformance test, linked, not copied |
| [conformance: bit-operators-work-at-the-width](../../../conformance/02-types/bit-operators-work-at-the-width.kav) | basic | conformance | already a conformance test, linked, not copied |
