# int.pow

`x.pow(n)` is `x ** n` for whole numbers of a fixed size (`Int`, `Int8` … `UInt64`), with `n` of `x`'s type. It panics when `n` is negative or the result doesn't fit ([14.2](../../../../docs/spec/14-standard-library/02-built-in-methods.md), [1.8](../../../../docs/spec/01-basics/08-operators.md)). `Int<bits: n>` and range types have no `pow`; floats use `**` or `math.pow`.

| Case | Category | Check | About |
|---|---|---|---|
| [basic-square](basic-square.kav) | basic | positive | 12 squared |
| [conformance: number-pow-and-checked-pow](../../../conformance/14-standard-library/number-pow-and-checked-pow.kav) | basic | conformance | already a conformance test, linked, not copied |
| [conformance: pow-gives-the-power-operator](../../../conformance/02-types/pow-gives-the-power-operator.kav) | basic | conformance | already a conformance test, linked, not copied |
| [forms-method-and-operator](forms-method-and-operator.kav) | forms | positive | `x.pow(n)` and `x ** n` |
| n/a | layout | | made by the tool from the other cases |
| [inputs-call-result](inputs-call-result.kav) | inputs | positive | the exponent from a call |
| [types.cases.toml](types.cases.toml) | types | positive, 8 rows | each whole-number type of a fixed size |
| [nest-in-subtraction](nest-in-subtraction.kav) | nest | positive | `2.pow(bits) - 1` |
| [chain-twice](chain-twice.kav) | chain | positive | pow of a pow |
| [places-module-constant](places-module-constant.kav) | places | positive | in a module constant |
| [mix-in-a-for-loop](mix-in-a-for-loop.kav) | mix | positive | the exponent from a `for` loop |
| [mix-match-guard.cases.toml](../mix-match-guard.cases.toml) | mix | positive, 1 row | the row `pow`: worked out in a `match`, with a guard on the sign |
| [edges.cases.toml](edges.cases.toml) | edges | positive, 9 rows | results at each type's ends, exponent 0, base 1 and -1 |
| [misuse-bits-type](misuse-bits-type.kav) | misuse | negative | pow on a `UInt<bits: 12>` |
| [conformance: number-pow-is-for-whole-numbers](../../../conformance/14-standard-library/number-pow-is-for-whole-numbers.kav) | misuse | conformance | already a conformance test, linked, not copied |
| [fails.cases.toml](fails.cases.toml) | fails | failure, 5 rows | past the type, a negative exponent |
| [conformance: number-pow-past-its-type-panics](../../../conformance/14-standard-library/number-pow-past-its-type-panics.kav) | fails | conformance | already a conformance test, linked, not copied |
| [recipes-pin-count](recipes-pin-count.kav) | recipes | positive | the number of PINs of a length |
| [recipes-read-digits](recipes-read-digits.kav) | recipes | positive | digits read by place value |
| [recipes-disk-usage](recipes-disk-usage.kav) | recipes | positive | disk usage in binary units |
| [stages-same.cases.toml](../stages-same.cases.toml) | stages | positive, 1 row | the row `pow`: a value that doesn't fail gives one result; a known value that always panics is a compile error: [stages-known-methods.cases.toml](../stages-known-methods.cases.toml) |
