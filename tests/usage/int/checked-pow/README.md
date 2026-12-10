# int.checked_pow

`x.checked_pow(n)` is `x.pow(n)` as an optional: `none` where `pow` would panic, for a negative `n` or a result that doesn't fit. Like `pow`, it is for whole numbers of a fixed size, `Int` and `Int8` … `UInt64` ([14.2](../../../../docs/spec/14-standard-library/02-built-in-methods.md)).

| Case | Category | Check | About |
|---|---|---|---|
| [basic-fits](basic-fits.kav) | basic | positive | 10 to the 4 fits a `UInt16` |
| n/a | forms | | one form: a method; `**` panics instead |
| n/a | layout | | made by the tool; no line break changes a call's meaning |
| [inputs-parameters](inputs-parameters.kav) | inputs | positive | parameters, one that fits and one that doesn't |
| n/a | types | | each fixed-size type is a row of the edges table; ranges are the misuse case |
| [nest-with-default](nest-with-default.kav) | nest | positive | inside `??` |
| [chain-optional-call](chain-optional-call.kav) | chain | positive | `?.is_odd()` on the result |
| [places-module-constant](places-module-constant.kav) | places | positive | in a module constant |
| [mix-for-loop](mix-for-loop.kav) | mix | positive | in a `for` loop, up to the first that doesn't fit |
| [edges.cases.toml](edges.cases.toml) | edges | positive, 7 rows | each type's ends, base 0, exponent 0 and negative |
| [misuse-range-type](misuse-range-type.kav) | misuse | negative | checked_pow on a range |
| n/a | fails | | checked_pow never panics |
| [recipes-doubling-growth](recipes-doubling-growth.kav) | recipes | positive | a doubling colony's size, or none |
| [recipes-password-space](recipes-password-space.kav) | recipes | positive | how many passwords a policy allows |
| [recipes-tile-levels](recipes-tile-levels.kav) | recipes | positive | zoom levels that fit a tile budget |
| [stages-same.cases.toml](../stages-same.cases.toml) | stages | positive, 1 row | the row `checked-pow`: knowing the value while compiling changes nothing |
| [conformance: number-pow-and-checked-pow](../../../conformance/14-standard-library/number-pow-and-checked-pow.kav) | basic | conformance | already a conformance test, linked, not copied |
