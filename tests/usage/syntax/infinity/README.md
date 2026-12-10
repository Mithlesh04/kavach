# infinity

`infinity` is a keyword for the `Float` larger than every number, the same value as `math.inf` (14.5); where a `Float32` is expected it is a `Float32`. `-infinity` is minus infinity. It prints as `inf`, and `x == infinity` gets no warning about rounding, as an infinity is exact. Whole numbers have no infinity: "no limit" for them is an optional that is `none`. As the end of a range, `0..infinity` never ends, and only a `for` counts it. Spec [1.7](../../../../docs/spec/01-basics/07-literals.md#infinity), [1.8](../../../../docs/spec/01-basics/08-operators.md).

| Case | Category | Check | About |
|---|---|---|---|
| [basic-nearest-distance](basic-nearest-distance.kav) | basic | positive | the smallest distance, searched from `infinity` |
| [forms.cases.toml](forms.cases.toml) | forms | positive, 4 rows | alone, with a minus, where a `Float32` is expected, with a minus there |
| [types.cases.toml](types.cases.toml) | types | positive, 6 rows | held in a `Float`, `Float32`, `Float?`, lists, a tuple |
| [nest.cases.toml](nest.cases.toml) | nest | positive, 7 rows | comparisons, `==` with no warning, `-`, `/`, a template, a list's `min` |
| [chain.cases.toml](chain.cases.toml) | chain | positive, 5 rows | then `is_infinite`, `is_finite`, `abs`, `min`, `max` |
| [places.cases.toml](places.cases.toml) | places | positive, 5 rows | a module constant, a parameter's default, a `for` range's end, a lambda, a `match` arm |
| [mix-nearest-store-or-none](mix-nearest-store-or-none.kav) | mix | positive | a search over records with an optional result and `??` |
| [edges.cases.toml](edges.cases.toml) | edges | positive, 6 rows | plus itself, times -1, `-(-x)`, not equal to `-infinity`, to `Float32`, above the largest float |
| [misuse.cases.toml](misuse.cases.toml) | misuse | negative, 4 rows | kept in an `Int32` and a `UInt8`, a range that never ends made a list or counted |
| [recipes-cheapest-courier](recipes-cheapest-courier.kav) | recipes | positive | the cheapest courier, infinite when none takes the parcel |
| [stages-known-infinity-to-int](stages-known-infinity-to-int.kav) | stages | negative | `Int(infinity)` is refused when compiling; worked out while running it panics, as in [float/convert-past.cases.toml](../../float/convert-past.cases.toml) |
| n/a | layout | | made by the tool from the cases above |
| n/a | inputs | | a keyword that takes nothing |
| n/a | fails | | `infinity` itself never fails; converting one to a whole number worked out while running panics, in [float/convert-past.cases.toml](../../float/convert-past.cases.toml) |

The float tables hold it too: [float/limits.cases.toml](../../float/limits.cases.toml), [float/literals.cases.toml](../../float/literals.cases.toml). Already conformance tests: [infinity-is-a-float](../../../conformance/01-basics/infinity-is-a-float.kav), [infinity-is-a-float32-where-one-is-expected](../../../conformance/01-basics/infinity-is-a-float32-where-one-is-expected.kav), [a-whole-number-has-no-infinity](../../../conformance/01-basics/a-whole-number-has-no-infinity.kav), [a-range-to-infinity-has-no-last-number](../../../conformance/01-basics/a-range-to-infinity-has-no-last-number.kav).
