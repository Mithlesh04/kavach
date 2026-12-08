# operator.bits

`& | ^ << >> ~` on whole numbers. `>>` keeps the sign; shifts panic when the count is negative or not less than the width, and `<<` when the result doesn't fit.

Spec: [1.8 Operators](../../../../docs/spec/01-basics/08-operators.md). Usage cases written from the spec; the rules themselves are checked in [tests/conformance/01-basics](../../../conformance/01-basics/).

| Case | Category | Check | About |
|---|---|---|---|
| [basic-mask-flags](basic-mask-flags.kav) | basic | positive | `&` keeps the bits two numbers share, so a mask tests one flag. |
| [types-flip.cases.toml](types-flip.cases.toml) | types | positive, 5 rows | `~` on each whole-number type |
| [types-shift.cases.toml](types-shift.cases.toml) | types | positive, 5 rows | `<<` and `>>` on each whole-number type |
| [types.cases.toml](types.cases.toml) | types | positive, 7 rows | `& | ^` on each whole-number type |
| [types-shift-by-an-int](types-shift-by-an-int.kav) | types | positive | The shift amount is always an Int, so a UInt16 is shifted by an Int variable without a conversion (Known-bug) |
| [nest.cases.toml](nest.cases.toml) | nest | positive, 6 rows | precedence among the bit operators and beside others |
| [edges.cases.toml](edges.cases.toml) | edges | positive, 6 rows | shifts at the edges, xor itself, literal forms |
| [misuse-mixed-types](misuse-mixed-types.kav) | misuse | negative | Both sides of `&` are one type: a UInt8 and an Int are refused until one is converted. |
| [misuse-shift-amount-not-int](misuse-shift-amount-not-int.kav) | misuse | negative | The shift amount is always an Int, even when the value shifted is a UInt8, so a UInt8 amount is refused (Known-bug) |
| [fails.cases.toml](fails.cases.toml) | fails | failure, 5 rows | negative and too-wide shifts, overflow |
| [recipes-pack-a-color](recipes-pack-a-color.kav) | recipes | positive | Red, green and blue are packed into one number with `<<` and `\|`, and green is read back with `>>` and `&`. |
| [stages-generated-shift](stages-generated-shift.kav) | stages | positive, test fail | A run with small bit numbers builds the permission mask, but kavach test also tries -1 and the largest Int, for which the shift panics. |
| [stages-known-shift-past-width](stages-known-shift-past-width.kav) | stages | negative | A shift of known values that always panics is a compile error, as an overflow of `+` is (Known-bug) |
