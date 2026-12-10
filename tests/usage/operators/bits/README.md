# operator.bits

`& | ^ << >> ~` on whole numbers. `>>` keeps the sign; shifts panic when the count is negative or not less than the width, and `<<` when the result doesn't fit.

Spec: [1.8 Operators](../../../../docs/spec/01-basics/08-operators.md). Usage cases written from the spec; the rules themselves are checked in [tests/conformance/01-basics](../../../conformance/01-basics/).

| Case | Category | Check | About |
|---|---|---|---|
| [basic-mask-flags](basic-mask-flags.kav) | basic | positive | `&` keeps the bits two numbers share, so a mask tests one flag. |
| [forms.cases.toml](forms.cases.toml) | forms | positive, 17 rows | each operator, its method (`bit_and`, `bit_or`, `bit_not`), its `op=`, and an own type's `BitXor` and `Shl` |
| [layout.cases.toml](layout.cases.toml) | layout | positive, 8 rows | broken after `& \| ^ <<`, `>>` and a leading `\|` inside parentheses, no spaces, a block comment between |
| [layout-breaks.cases.toml](layout-breaks.cases.toml) | layout | negative, 5 rows | a line that starts with `& \| ^ <<`, or ends with `>>`, ends the statement (1.1) |
| [inputs.matrix.toml](inputs.matrix.toml) | inputs | positive; matrix, pairwise | `& \| ^ << >>` × the left side from a literal, hex literal, const, let, call, field, item, group, `??`, `if` × the right side from a literal, binary literal, const, let, call, item, group, method |
| [types-flip.cases.toml](types-flip.cases.toml) | types | positive, 5 rows | `~` on each whole-number type |
| [types-shift.cases.toml](types-shift.cases.toml) | types | positive, 5 rows | `<<` and `>>` on each whole-number type |
| [types.cases.toml](types.cases.toml) | types | positive, 7 rows | `& | ^` on each whole-number type |
| [types-shift-by-an-int](types-shift-by-an-int.kav) | types | positive | The shift amount is always an Int, so a UInt16 is shifted by an Int variable without a conversion |
| [nest.cases.toml](nest.cases.toml) | nest | positive, 6 rows | precedence among the bit operators and beside others |
| [chain.cases.toml](chain.cases.toml) | chain | positive, 6 rows | the result feeds `count_ones`, `leading_zeros`, `trailing_zeros`, `is_odd`, `abs`, `String(…).len()` |
| [places.matrix.toml](places.matrix.toml) | places | positive; matrix, pairwise | `& \| ^ << >>` × a module constant, function, method, lambda, task, loop, match arm, if, template, list item, default, `require` |
| [mix.cases.toml](mix.cases.toml) | mix | positive, 4 rows | flags set in a `for` loop, a `match` on a mask, `filter`, a comparison after a mask |
| [mix-types-in-places.matrix.toml](mix-types-in-places.matrix.toml) | mix | positive; matrix, pairwise | `& \| ^ << >>` on Int, Int8, UInt8, UInt16, UInt64, `Int<bits: 12>`, `UInt<bits: 12>` and `Int<bits: 128>` × an if condition, template, argument, `return`, typed lambda, match guard, `op=` |
| [mix-precedence.cases.toml](mix-precedence.cases.toml) | mix | positive, 13 rows | bit operators beside `~`, `+ -`, `**`, `==`, `and`, `..` and `??`, and among themselves on a UInt8 |
| [mix-with-features.cases.toml](mix-with-features.cases.toml) | mix | positive, 14 rows | a dict of optionals in a `for` and `match`, a `BitAnd` bound, a record's method, named arguments, a union's fields, `?.` and `??`, `try` and `fail`, tasks, a `Shared`, a frozen list, a template, a set, `while` with `break`, a block's last value |
| [mix-example-and-test](mix-example-and-test.kav) | mix | positive, test pass | A mask from a module constant is checked by `example` lines and a `test` block, and main prints it. |
| [edges.cases.toml](edges.cases.toml) | edges | positive, 6 rows | shifts at the edges, xor itself, literal forms |
| [misuse-mixed-types](misuse-mixed-types.kav) | misuse | negative | Both sides of `&` are one type: a UInt8 and an Int are refused until one is converted. |
| [misuse-shift-amount-not-int](misuse-shift-amount-not-int.kav) | misuse | negative | The shift amount is always an Int, even when the value shifted is a UInt8, so a UInt8 amount is refused |
| [misuse-combinations.cases.toml](misuse-combinations.cases.toml) | misuse | negative, 3 rows | `&` on a range type in a condition, `>>` on a Float in a lambda, `&` on an optional in a template |
| [fails.cases.toml](fails.cases.toml) | fails | failure, 5 rows | negative and too-wide shifts, overflow |
| [recipes-pack-a-color](recipes-pack-a-color.kav) | recipes | positive | Red, green and blue are packed into one number with `<<` and `\|`, and green is read back with `>>` and `&`. |
| [recipes-file-permission-flags](recipes-file-permission-flags.kav) | recipes | positive | permission flags granted, taken and checked |
| [recipes-subnet-mask-from-a-prefix](recipes-subnet-mask-from-a-prefix.kav) | recipes | positive | a subnet mask from a prefix length |
| [stages-generated-shift](stages-generated-shift.kav) | stages | positive, test fail | A run with small bit numbers builds the permission mask, but kavach test also tries -1 and the largest Int, for which the shift panics. |
| [stages-known-shift-past-width](stages-known-shift-past-width.kav) | stages | negative | A shift of known values that always panics is a compile error, as an overflow of `+` is |
