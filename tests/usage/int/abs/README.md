# int.abs

`x.abs()` gives the absolute value of a whole number, in its own type. For the smallest value of a signed type, the result is one past the largest, so it panics ([14.2](../../../../docs/spec/14-standard-library/02-built-in-methods.md), [5.6](../../../../docs/spec/05-errors.md)). Floats have their own `abs` in [float/abs](../../float/abs/README.md); `math.abs(x)` is in [std-math/abs](../../std-math/abs/README.md).

| Case | Category | Check | About |
|---|---|---|---|
| [basic-negative-balance](basic-negative-balance.kav) | basic | positive | abs of -250 is 250 |
| [forms-function-form](forms-function-form.kav) | forms | positive | the method and `math.abs` agree |
| n/a | layout | | made by the tool; no line break changes a call's meaning |
| [inputs-call-result](inputs-call-result.kav) | inputs | positive | abs of a call's result |
| n/a | types | | each whole-number type is a row of the edges and fails tables |
| [nest-in-arithmetic](nest-in-arithmetic.kav) | nest | positive | abs of a difference inside a division |
| [chain-then-min](chain-then-min.kav) | chain | positive | abs, then min |
| [places-module-constant](places-module-constant.kav) | places | positive | in a module constant |
| [mix-for-loop](mix-for-loop.kav) | mix | positive | in a `for` loop, adding distances |
| [mix-match-guard.cases.toml](../mix-match-guard.cases.toml) | mix | positive, 1 row | the row `abs`: worked out in a `match`, with a guard on the sign |
| [edges.cases.toml](edges.cases.toml) | edges | positive, 7 rows | zero, one above the smallest, the largest unsigned, a range |
| [misuse-argument](misuse-argument.kav) | misuse | negative | abs takes no argument |
| [fails.cases.toml](fails.cases.toml) | fails | failure, 4 rows | abs of the smallest signed value panics |
| [recipes-largest-swing](recipes-largest-swing.kav) | recipes | positive | the largest change between readings |
| [recipes-biggest-weather-change](recipes-biggest-weather-change.kav) | recipes | positive | the day the high changed most |
| [recipes-lift-travel](recipes-lift-travel.kav) | recipes | positive | how far each lift travels |
| [stages-same.cases.toml](../stages-same.cases.toml) | stages | positive, 1 row | the row `abs`: a value that doesn't fail gives one result; a known value that always panics is a compile error: [stages-known-methods.cases.toml](../stages-known-methods.cases.toml) |
| [conformance: number-methods](../../../conformance/14-standard-library/number-methods.kav) | basic | conformance | already a conformance test, linked, not copied |
| [conformance: number-abs-on-every-number-type](../../../conformance/14-standard-library/number-abs-on-every-number-type.kav) | basic | conformance | already a conformance test, linked, not copied |
| [conformance: abs-of-the-smallest-int-panics](../../../conformance/14-standard-library/abs-of-the-smallest-int-panics.kav) | fails | conformance | already a conformance test, linked, not copied |
| [conformance: number-abs-of-the-smallest-int8-panics](../../../conformance/14-standard-library/number-abs-of-the-smallest-int8-panics.kav) | fails | conformance | already a conformance test, linked, not copied |
| [conformance: abs-of-a-wide-number-is-checked-at-its-width](../../../conformance/02-types/abs-of-a-wide-number-is-checked-at-its-width.kav) | basic | conformance | already a conformance test, linked, not copied |
| [conformance: a-minus-before-a-literal-belongs-to-it](../../../conformance/01-basics/a-minus-before-a-literal-belongs-to-it.kav) | nest | conformance | already a conformance test, linked, not copied: `-n.abs()` is `-(n.abs())` |
