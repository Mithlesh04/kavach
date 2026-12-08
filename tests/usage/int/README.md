# int

The whole-number types: `Int` (64 bits, signed), the sized `Int8`, `Int16`, `Int32`, `UInt8`, `UInt16`, `UInt32` and `UInt64`, any width as `Int<bits: n>` and `UInt<bits: n>`, and a range as `Int<range: a..=b>` ([2.1](../../../docs/spec/02-types/01-built-in-types.md), [2.9](../../../docs/spec/02-types/09-generics.md)). Literals are in [1.7](../../../docs/spec/01-basics/07-literals.md), operators in [1.8](../../../docs/spec/01-basics/08-operators.md), overflow in [5.6](../../../docs/spec/05-errors.md), and the methods in [14.2](../../../docs/spec/14-standard-library/02-built-in-methods.md) and [2.16](../../../docs/spec/02-types/16-operators.md). `BigInt` is its own group, [bigint](../bigint/README.md). Tables that take their rows from [values.toml](../values.toml) cover its eleven whole-number types.

| Item or file | Category or dimension | Cases | About |
|---|---|---|---|
| [limits.cases.toml](limits.cases.toml) | limits | positive, 11 rows | each type's smallest and largest value |
| [limits-past.cases.toml](limits-past.cases.toml) | limits | negative, 19 rows | a literal one past either end |
| [limits-over.cases.toml](limits-over.cases.toml) | limits | failure, 11 rows | the largest + 1 panics |
| [limits-under.cases.toml](limits-under.cases.toml) | limits | failure, 11 rows | the smallest - 1 panics |
| [literals.cases.toml](literals.cases.toml) | literals | positive, 11 rows | hex, octal, binary, `_`, a minus, text read while compiling |
| [literals-bad.cases.toml](literals-bad.cases.toml) | literals | negative, 3 rows | a fraction, text that isn't a number or doesn't fit |
| [declare.matrix.toml](declare.matrix.toml) | declare | positive, pairwise | `let` and `const`, every spelling, typed or converted |
| [declare-same.cases.toml](declare-same.cases.toml) | declare | positive, 9 rows | two spellings of one type |
| [declare-apart.cases.toml](declare-apart.cases.toml) | declare | negative, 9 rows | two types, no implicit conversion |
| [convert.matrix.toml](convert.matrix.toml) | convert | positive, pairwise | every whole-number type to every number type |
| [convert-past.cases.toml](convert-past.cases.toml) | convert | failure, 13 rows | a value past the target panics |
| [convert-try.cases.toml](convert-try.cases.toml) | convert | positive, 9 rows | under `catch`, a `SizeError` with the same text |
| [convert-float.cases.toml](convert-float.cases.toml) | convert | positive, 9 rows | a float or `Decimal` cut toward zero |
| [convert-text.cases.toml](convert-text.cases.toml) | convert | positive, 10 rows | text read as a number, or the fallback |
| [convert-char.cases.toml](convert-char.cases.toml) | convert | positive, 5 rows | a `Char`'s code point and back |
| [convert-to-text.cases.toml](convert-to-text.cases.toml) | convert | positive, 11 rows | `String(x)` at each type's ends |
| [ops.matrix.toml](ops.matrix.toml) | ops | positive, pairwise | arithmetic and comparisons on every type |
| [ops-bits.matrix.toml](ops-bits.matrix.toml) | ops | positive, pairwise | `& \| ^ << >>` on every type with bits |
| [ops-not.cases.toml](ops-not.cases.toml) | ops | positive, 9 rows | `~` at each width |
| [ops-signs.cases.toml](ops-signs.cases.toml) | ops | positive, 5 rows | `/`, `%` and `>>` with negative numbers |
| [ops-overflow.cases.toml](ops-overflow.cases.toml) | ops | failure, 10 rows | a product past the type panics |
| [ops-zero.cases.toml](ops-zero.cases.toml) | ops | failure, 8 rows | `/` and `%` by zero panic |
| [ops-shift-past.cases.toml](ops-shift-past.cases.toml) | ops | failure, 5 rows | a shift past the width, or negative, panics |
| [ops-mixed.cases.toml](ops-mixed.cases.toml) | ops | negative, 8 rows | two number types in one operation |
| [stages-known.cases.toml](stages-known.cases.toml) | stages | negative, 9 rows | known operands that always overflow or divide by zero: a compile error; the same values passed in panic (limits and ops tables) |
| [types-bits-n.cases.toml](types-bits-n.cases.toml) | types | positive, 6 rows | `count_ones`, `leading_zeros`, `trailing_zeros`, `is_even` and `is_odd` on `Int<bits: n>` and `UInt<bits: n>` |
| [stages-known-methods.cases.toml](stages-known-methods.cases.toml) | stages | negative, 6 rows | a known value that always makes `abs`, `neg`, unary `-`, `add` or `pow` panic: a compile error (1.8) |
| [stages-same.cases.toml](stages-same.cases.toml) | stages | positive, 28 rows | each method on a constant and on a parameter gives one result |
| [stages-known-convert-const](stages-known-convert-const.kav) | stages | negative | A const that doesn't fit Int8 is a known value, so converting it is refused while compiling, where a parameter of the same value panics (Known-bug) |
| [stages-known-convert.cases.toml](stages-known-convert.cases.toml) | stages | negative, 6 rows | …(…) of a known value that doesn't fit always panics, so the compiler refuses it; the same value passed in while running panics instead (convert-past) (Known-bug) |
| [abs/](abs/README.md) | method | 11 cases | the absolute value |
| [min/](min/README.md) | method | 11 cases | the smaller of two |
| [max/](max/README.md) | method | 11 cases | the larger of two |
| [clamp/](clamp/README.md) | method | 11 cases | limited to `lo..=hi` |
| [checked-add/](checked-add/README.md) | method | 9 cases | `+`, or `none` on overflow |
| [checked-sub/](checked-sub/README.md) | method | 9 cases | `-`, or `none` on overflow |
| [checked-mul/](checked-mul/README.md) | method | 9 cases | `*`, or `none` on overflow |
| [checked-div/](checked-div/README.md) | method | 9 cases | `/`, or `none` on overflow or by zero |
| [wrapping-add/](wrapping-add/README.md) | method | 10 cases | `+` that wraps at the width |
| [pow/](pow/README.md) | method | 12 cases | `x ** n` |
| [checked-pow/](checked-pow/README.md) | method | 9 cases | `x ** n`, or `none` |
| [is-even/](is-even/README.md) | method | 9 cases | a multiple of 2 |
| [is-odd/](is-odd/README.md) | method | 9 cases | not a multiple of 2 |
| [count-ones/](count-ones/README.md) | method | 9 cases | how many bits are 1 |
| [leading-zeros/](leading-zeros/README.md) | method | 10 cases | 0 bits before the highest 1 |
| [trailing-zeros/](trailing-zeros/README.md) | method | 10 cases | 0 bits after the lowest 1 |
| [div-floor/](div-floor/README.md) | method | 11 cases | division rounded down |
| [mod/](mod/README.md) | method | 11 cases | the remainder with the sign of the divisor |
| [add/](add/README.md) | method | 12 cases | `Add`'s method, `+` |
| [sub/](sub/README.md) | method | 12 cases | `Sub`'s method, `-` |
| [mul/](mul/README.md) | method | 12 cases | `Mul`'s method, `*` |
| [div/](div/README.md) | method | 12 cases | `Div`'s method, `/` |
| [rem/](rem/README.md) | method | 12 cases | `Rem`'s method, `%` |
| [neg/](neg/README.md) | method | 12 cases | `Neg`'s method, unary `-` |
| [compare/](compare/README.md) | method | 11 cases | `Comparable`'s method |
| [bit-and/](bit-and/README.md) | method | 11 cases | `BitAnd`'s method, `&` |
| [bit-or/](bit-or/README.md) | method | 11 cases | `BitOr`'s method, `\|` |
| [bit-not/](bit-not/README.md) | method | 11 cases | `BitNot`'s method, `~` |
| [conformance: sized-integers-hold-their-full-range](../../conformance/02-types/sized-integers-hold-their-full-range.kav) | limits | conformance | already a conformance test, linked, not copied |
| [conformance: integer-literals](../../conformance/01-basics/integer-literals.kav) | literals | conformance | already a conformance test, linked, not copied |
| [conformance: negative-literals-reach-the-minimum](../../conformance/01-basics/negative-literals-reach-the-minimum.kav) | literals | conformance | already a conformance test, linked, not copied |
| [conformance: a-literal-too-big-for-its-bits-is-an-error](../../conformance/02-types/a-literal-too-big-for-its-bits-is-an-error.kav) | literals | conformance | already a conformance test, linked, not copied |
| [conformance: a-width-is-from-1-to-65535-bits](../../conformance/02-types/a-width-is-from-1-to-65535-bits.kav) | declare | conformance | already a conformance test, linked, not copied |
| [conformance: an-empty-range-type-is-an-error](../../conformance/02-types/an-empty-range-type-is-an-error.kav) | declare | conformance | already a conformance test, linked, not copied |
| [conformance: a-number-in-a-type-has-a-name](../../conformance/02-types/a-number-in-a-type-has-a-name.kav) | declare | conformance | already a conformance test, linked, not copied |
| [conformance: uint-is-written-with-its-bits](../../conformance/02-types/uint-is-written-with-its-bits.kav) | declare | conformance | already a conformance test, linked, not copied |
| [conformance: whole-numbers-convert-exactly-between-types](../../conformance/02-types/whole-numbers-convert-exactly-between-types.kav) | convert | conformance | already a conformance test, linked, not copied |
| [conformance: numbers-read-from-text-at-their-limits](../../conformance/02-types/numbers-read-from-text-at-their-limits.kav) | convert | conformance | already a conformance test, linked, not copied |
| [conformance: try-into-bits-fails-with-a-size-error](../../conformance/02-types/try-into-bits-fails-with-a-size-error.kav) | convert | conformance | already a conformance test, linked, not copied |
| [convert-bool](convert-bool.kav) | convert | negative | A Bool is not a number, so Int(true) is a compile error; an if gives the number |
| [convert-char-past](convert-char-past.kav) | convert | failure | A Char whose code point doesn't fit the whole-number type panics when it is converted while running |
| [conformance: sized-integers-do-not-mix](../../conformance/02-types/sized-integers-do-not-mix.kav) | declare | conformance | already a conformance test, linked, not copied |
| [conformance: bit-operators-on-a-range-are-errors](../../conformance/02-types/bit-operators-on-a-range-are-errors.kav) | ops | conformance | already a conformance test, linked, not copied |
| [conformance: shifts-move-bits](../../conformance/01-basics/shifts-move-bits.kav) | ops | conformance | already a conformance test, linked, not copied |
| [conformance: a-range-keeps-its-range-through-arithmetic](../../conformance/02-types/a-range-keeps-its-range-through-arithmetic.kav) | ops | conformance | already a conformance test, linked, not copied |
| [conformance: arithmetic-that-always-panics-is-an-error](../../conformance/01-basics/arithmetic-that-always-panics-is-an-error.kav) | ops | conformance | already a conformance test, linked, not copied |
| [conformance: division-by-a-known-zero-is-an-error](../../conformance/01-basics/division-by-a-known-zero-is-an-error.kav) | ops | conformance | already a conformance test, linked, not copied |

Not written, as the spec doesn't settle them: `wrapping_sub` and `wrapping_mul` (5.6 names only `wrapping_add`), `Int.largest` and the like (2, Open questions). `is_even`, `count_ones` and the others on `Int<bits: n>`: [types-bits-n.cases.toml](types-bits-n.cases.toml).
