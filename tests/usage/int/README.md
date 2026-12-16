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
| [stages-known-convert-const](stages-known-convert-const.kav) | stages | negative | A const that doesn't fit Int8 is a known value, so converting it is refused while compiling, where a parameter of the same value panics |
| [stages-known-convert.cases.toml](stages-known-convert.cases.toml) | stages | negative, 6 rows | …(…) of a known value that doesn't fit always panics, so the compiler refuses it; the same value passed in while running panics instead (convert-past) |
| [limits-widths.cases.toml](limits-widths.cases.toml) | limits | positive, 28 rows | `Int<bits: n>` and `UInt<bits: n>` from 1 to 256 bits take their smallest and largest |
| [limits-widths-past.cases.toml](limits-widths-past.cases.toml) | limits | negative, 56 rows | a literal one past either end of each width |
| [limits-widths-over.cases.toml](limits-widths-over.cases.toml) | limits | failure, 54 rows | the largest + 1 and the smallest - 1 of each width panic |
| [limits-widest.cases.toml](limits-widest.cases.toml) | limits | positive, 4 rows | 65,535 bits, the widest, holds its ends |
| [limits-widest-past.cases.toml](limits-widest-past.cases.toml) | limits | negative, 3 rows | a constant one past the widest width |
| [limits-widest-over.cases.toml](limits-widest-over.cases.toml) | limits | failure, 3 rows | the widest width's ends passed while running |
| [limits-ranges.cases.toml](limits-ranges.cases.toml) | limits | positive, 8 rows | ranges of one value, all negative, across zero, as wide as `Int` |
| [limits-ranges-past.cases.toml](limits-ranges-past.cases.toml) | limits | negative, 7 rows | a literal one past either end of a range |
| [limits-ranges-over.cases.toml](limits-ranges-over.cases.toml) | limits | failure, 7 rows | a range left while running panics, naming it as `a..=b` |
| [declare-widths.cases.toml](declare-widths.cases.toml) | declare | positive, 7 rows | a width or a range's ends given as constants known while compiling |
| [declare-widths-refused.cases.toml](declare-widths-refused.cases.toml) | declare | negative, 8 rows | a width past 1 to 65,535, an empty range |
| [declare-width-from-a-let](declare-width-from-a-let.kav) | declare | negative | a width from a `let` is not known while compiling |
| [convert-edges.matrix.toml](convert-edges.matrix.toml) | convert | positive, full | each type's ends into 65, 128 and 256 bits, `BigInt` and `Decimal`, exactly |
| [convert-widths.matrix.toml](convert-widths.matrix.toml) | convert | positive and failure, full | into widths from 1 to 256 bits and ranges: each end fits, one past panics |
| [convert-widths-try.matrix.toml](convert-widths-try.matrix.toml) | convert | positive, full | the same values one past, under `catch`: a `SizeError` |
| [ops-mixed.matrix.toml](ops-mixed.matrix.toml) | ops | negative, pairwise | two whole-number types, or one and another number type, in each operator |
| [mix-match-guard.cases.toml](mix-match-guard.cases.toml) | mix | positive, 20 rows | each method worked out in a `match` with `0` and a guard on the sign |
| [mix-block-if.cases.toml](mix-block-if.cases.toml) | mix | positive, 18 rows | a block's last value doubles each method's result, and `if`/`else if` grades it |
| [mix-dict-of-tuples.cases.toml](mix-dict-of-tuples.cases.toml) | mix | positive, 28 rows | a `for` over a dict keeps each reading beside its result in a tuple; the dict prints whole |
| [mix-error-catch-continue.cases.toml](mix-error-catch-continue.cases.toml) | mix | positive, 24 rows | a function fails with an `Error` when the method's test holds; `catch` prints it and goes on with `continue` |
| [mix-error-try.cases.toml](mix-error-try.cases.toml) | mix | positive, 19 rows | a function fails with a union variant past a limit; `try` in a loop passes it on, `main` catches it |
| [mix-for-continue.cases.toml](mix-for-continue.cases.toml) | mix | positive, 24 rows | a `for` keeps the readings the method's test passes, with `continue`, and counts the rest |
| [mix-frozen-list.cases.toml](mix-frozen-list.cases.toml) | mix | positive, 28 rows | each method mapped over a frozen list |
| [mix-if-let.cases.toml](mix-if-let.cases.toml) | mix | positive, 28 rows | each method on a list's first item, in an `if let` with an `else` |
| [mix-lambda-closure.cases.toml](mix-lambda-closure.cases.toml) | mix | positive, 28 rows | a lambda keeps a copy of a local label beside each method's result |
| [mix-match-flag.cases.toml](mix-match-flag.cases.toml) | mix | positive, 24 rows | the method's test as the guard of a `match` arm |
| [mix-module-constant-example.cases.toml](mix-module-constant-example.cases.toml) | mix | positive, 28 rows | a module constant in an `example` line, with a `require` that keeps generated values from panicking |
| [mix-named-default.cases.toml](mix-named-default.cases.toml) | mix | positive, 28 rows | each method in a function whose parameters have defaults, called with named arguments |
| [mix-optional-chain.cases.toml](mix-optional-chain.cases.toml) | mix | positive, 26 rows | `?.` on a list's first item, with `??` for an empty list |
| [mix-record-method.cases.toml](mix-record-method.cases.toml) | mix | positive, 28 rows | a record keeps the reading in a field, and its method shows the result |
| [mix-spawn-wait.cases.toml](mix-spawn-wait.cases.toml) | mix | positive, 28 rows | two spawned tasks work each method out, and `main` waits for them in order |
| [mix-union-payload.cases.toml](mix-union-payload.cases.toml) | mix | positive, 28 rows | a `match` takes the reading out of a variant's payload |
| [mix-while-break.cases.toml](mix-while-break.cases.toml) | mix | positive, 20 rows | a `while` raises a reading and breaks once the method's result passes a limit |
| [mix-contract-ensure.cases.toml](mix-contract-ensure.cases.toml) | mix | positive, 23 rows | a `require` bounds the reading and an `ensure` holds for the method's result |
| [mix-contract-checked.cases.toml](mix-contract-checked.cases.toml) | mix | positive, 5 rows | an `ensure` with `or`: each `checked_` method gives `none` or the value it stands for |
| [misuse-bit-methods-on-a-range.cases.toml](misuse-bit-methods-on-a-range.cases.toml) | misuse | negative, 3 rows | `bit_and`, `bit_or` and `bit_not` on a range, which has no bits |
| [mix-generic-bound.cases.toml](mix-generic-bound.cases.toml) | mix | positive, 30 rows | each operator method in a function on any `T` with its interface as the bound, on sized types |
| [mix-checked-match.cases.toml](mix-checked-match.cases.toml) | mix | positive, 16 rows | a `match` on each `checked_` method's optional: `none`, a guard, any other value, in a `for` |
| [mix-panic-in-loop.cases.toml](mix-panic-in-loop.cases.toml) | mix | failure, 10 rows | a `for` prints two results, then a third reading, passed in while running, makes `abs`, `neg`, `add`, `sub`, `mul` or `pow` panic |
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
| [text/](text/README.md) | method | 82 cases | a number as text for people, with places and thousands marks |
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
| [declare-numbers-not-allowed.cases.toml](declare-numbers-not-allowed.cases.toml) | declare | negative, 4 rows | widths and ranges out of their limits, as a field's type |
| [conformance: bit-operators-on-a-range-are-errors](../../conformance/02-types/bit-operators-on-a-range-are-errors.kav) | ops | conformance | already a conformance test, linked, not copied |
| [conformance: shifts-move-bits](../../conformance/01-basics/shifts-move-bits.kav) | ops | conformance | already a conformance test, linked, not copied |
| [conformance: a-range-keeps-its-range-through-arithmetic](../../conformance/02-types/a-range-keeps-its-range-through-arithmetic.kav) | ops | conformance | already a conformance test, linked, not copied |
| [conformance: arithmetic-that-always-panics-is-an-error](../../conformance/01-basics/arithmetic-that-always-panics-is-an-error.kav) | ops | conformance | already a conformance test, linked, not copied |
| [conformance: division-by-a-known-zero-is-an-error](../../conformance/01-basics/division-by-a-known-zero-is-an-error.kav) | ops | conformance | already a conformance test, linked, not copied |

Not written, as the spec doesn't settle them: `wrapping_sub` and `wrapping_mul` (5.6 names only `wrapping_add`), `Int.largest` and the like (2, Open questions). `is_even`, `count_ones` and the others on `Int<bits: n>`: [types-bits-n.cases.toml](types-bits-n.cases.toml).
