# operator.power

`a ** b` is `a` to the power `b`, both the same number type. It groups from the right and binds tighter than a minus on its left; for whole numbers it panics on a negative exponent or a result that doesn't fit.

Spec: [1.8 Operators](../../../../docs/spec/01-basics/08-operators.md). Usage cases written from the spec; the rules themselves are checked in [tests/conformance/01-basics](../../../conformance/01-basics/).

| Case | Category | Check | About |
|---|---|---|---|
| [basic-square-area](basic-square-area.kav) | basic | positive | `a ** b` is a to the power b: a square's area is its side to the power 2. |
| [forms.cases.toml](forms.cases.toml) | forms | positive, 7 rows | the operator, `pow`, `**=`, multiplied out, floats, an own type's `Pow` operator and method |
| [layout.cases.toml](layout.cases.toml) | layout | positive, 5 rows | broken after `**`, inside parentheses, over three lines, no spaces, a block comment between |
| [layout-breaks.cases.toml](layout-breaks.cases.toml) | layout | negative, 1 row | a line that starts with `**` ends the statement before it (1.1) |
| [inputs.matrix.toml](inputs.matrix.toml) | inputs | positive; matrix, pairwise | the base from a literal, const, let, call, field, item, group, `??`, `if`, method × the power the same ways |
| [types.cases.toml](types.cases.toml) | types | positive, 8 rows | `**` on each number type |
| [nest.cases.toml](nest.cases.toml) | nest | positive, 5 rows | precedence and grouping from the right |
| [chain.cases.toml](chain.cases.toml) | chain | positive, 5 rows | the power feeds `min`, `is_even`, `count_ones`, `String(…).len()`, `fract` |
| [places.cases.toml](places.cases.toml) | places | positive, 11 rows | a module constant, function, method, lambda, task, loop, match arm, if, template, default, `require` |
| [mix.cases.toml](mix.cases.toml) | mix | positive, 4 rows | with a `for` over a range, `map` and `sum`, `checked_pow` and `??`, a bit operator |
| [edges.cases.toml](edges.cases.toml) | edges | positive, 6 rows | zero, one, minus one, the largest power of 2, past Int |
| [misuse-decimal-power](misuse-decimal-power.kav) | misuse | negative | `**` is not defined for Decimal; multiply instead. |
| [misuse-mixed-types](misuse-mixed-types.kav) | misuse | negative | Both sides of `**` are the same number type: an Int to a Float power is refused. |
| [fails.cases.toml](fails.cases.toml) | fails | failure, 3 rows | a negative exponent and overflow while running |
| [recipes-count-pins](recipes-count-pins.kav) | recipes | positive | The number of PINs of a given length is 10 to the power of the length. |
| [recipes-file-size-in-units](recipes-file-size-in-units.kav) | recipes | positive | a file size in its largest unit |
| [recipes-right-triangles](recipes-right-triangles.kav) | recipes | positive | right triangles found with squares |
| [stages-generated-digits](stages-generated-digits.kav) | stages | positive, test fail | A run with 4 digits prints the PIN count, but kavach test also tries a negative and a huge digit count, for which a whole-number power panics. |
| [stages-known-power-past-largest](stages-known-power-past-largest.kav) | stages | negative | `**` of known Int8 values whose result doesn't fit always panics, so it is a compile error, as an overflow of `*` is |
