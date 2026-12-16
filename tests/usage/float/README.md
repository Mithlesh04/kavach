# float

The float types: `Float`, 64-bit, and `Float32`, 32-bit, rounded to single precision at every step. Both follow IEEE 754: they have `-0.0`, `inf`, `-inf` and `NaN`, and a value past the largest is an infinity, not a panic. There are no implicit conversions to or from other number types ([2.1](../../../docs/spec/02-types/01-built-in-types.md), [1.7](../../../docs/spec/01-basics/07-literals.md), [1.11](../../../docs/spec/01-basics/11-how-values-are-printed.md)).

| Item or file | Category or dimension | Cases | About |
|---|---|---|---|
| [limits.cases.toml](limits.cases.toml) | limits | 15 rows | the largest, lowest and smallest values, both zeros, infinities, `NaN` |
| [limits-past.cases.toml](limits-past.cases.toml) | limits | 4 rows | a literal past the type's range: a compile error |
| [limits-overflow.cases.toml](limits-overflow.cases.toml) | limits | 7 rows | past the range while running: an infinity or a zero |
| [literals.cases.toml](literals.cases.toml) | literals | 13 rows | points, exponents, where print switches to the exponent form, constants rounded once |
| [literals-bad.cases.toml](literals-bad.cases.toml) | literals | 3 rows | text that isn't a float, read while compiling: a compile error |
| [declare.matrix.toml](declare.matrix.toml) | declare | pairwise | `let` and `const`, with the type written or by conversion |
| [declare-apart.cases.toml](declare-apart.cases.toml) | declare | 7 rows | no implicit conversion to or from a float: a compile error |
| [convert.cases.toml](convert.cases.toml) | convert | 12 rows | to every other number type and to text |
| [convert-narrow.cases.toml](convert-narrow.cases.toml) | convert | 4 rows | `Float` to `Float32`: rounded to single precision |
| [convert-past.cases.toml](convert-past.cases.toml) | convert | 6 rows | to a whole number it doesn't fit: a panic |
| [convert-text.cases.toml](convert-text.cases.toml) | convert | 7 rows | read from text, or the fallback |
| [ops.matrix.toml](ops.matrix.toml) | ops | pairwise | each arithmetic and order operator on both types |
| [ops-special.cases.toml](ops-special.cases.toml) | ops | 12 rows | infinities, `NaN`, signed zeros, run-time rounding |
| [ops-mixed.cases.toml](ops-mixed.cases.toml) | ops | 5 rows | a float with another number type: a compile error |
| [stages-rounding.cases.toml](stages-rounding.cases.toml) | stages | 4 rows | literals worked out exactly while compiling, parameters rounded at each step |
| [stages-past.cases.toml](stages-past.cases.toml) | stages | 3 rows | past `Float32`'s range: a literal is a compile error ([limits-past](limits-past.cases.toml)), a value converted while running is an infinity |
| [stages-same.cases.toml](stages-same.cases.toml) | stages | 13 rows | each method gives the same for a constant and for a parameter |
| [abs/](abs/README.md) | method | 11 | `x.abs()` |
| [min/](min/README.md) | method | 11 | `x.min(y)` |
| [max/](max/README.md) | method | 11 | `x.max(y)` |
| [clamp/](clamp/README.md) | method | 12 | `x.clamp(lo, hi)` |
| [compare/](compare/README.md) | method | 10 | `x.compare(y)`, the order of `Comparable` |
| [is-nan/](is-nan/README.md) | method | 9 | `x.is_nan()` |
| [is-finite/](is-finite/README.md) | method | 9 | `x.is_finite()` |
| [is-infinite/](is-infinite/README.md) | method | 9 | `x.is_infinite()` |
| [near/](near/README.md) | method | 9 | `x.near(y)` |
| [fract/](fract/README.md) | method | 10 | `x.fract()` |
| [bits/](bits/README.md) | method | 9 | `x.bits()` |
| [from-bits/](from-bits/README.md) | method | 9 | `Float.from_bits(n)` |
| [text/](text/README.md) | method | 41 | a number as text for people, with places and thousands marks |
| [conformance: floats-print-with-a-point-or-an-exponent](../../conformance/02-types/floats-print-with-a-point-or-an-exponent.kav) | literals | conformance | already a conformance test, linked, not copied |
| [conformance: float32-is-single-precision](../../conformance/02-types/float32-is-single-precision.kav) | ops | conformance | already a conformance test, linked, not copied |
| [conformance: negative-zero-and-infinities](../../conformance/02-types/negative-zero-and-infinities.kav) | limits | conformance | already a conformance test, linked, not copied |
| [conformance: float-division-by-zero-does-not-panic](../../conformance/02-types/float-division-by-zero-does-not-panic.kav) | ops | conformance | already a conformance test, linked, not copied |
| [conformance: nan-comparisons-are-false](../../conformance/02-types/nan-comparisons-are-false.kav) | ops | conformance | already a conformance test, linked, not copied |
| [conformance: a-float32-literal-must-fit](../../conformance/02-types/a-float32-literal-must-fit.kav) | literals | conformance | already a conformance test, linked, not copied |
| [literals-whole.cases.toml](literals-whole.cases.toml) | literals | negative, 2 rows | A … can't hold the whole number … exactly: a compile error that says to write … for the nearest |
| [mix-record-method.cases.toml](mix-record-method.cases.toml) | mix | positive, 12 rows | each method inside a method of a record |
| [mix-dict-of-tuples.cases.toml](mix-dict-of-tuples.cases.toml) | mix | positive, 12 rows | each method's result in a tuple, in a dict built in a `for` loop |
| [mix-lambda-closure.cases.toml](mix-lambda-closure.cases.toml) | mix | positive, 12 rows | each method in a lambda that keeps a copy of a local |
| [mix-spawn-wait.cases.toml](mix-spawn-wait.cases.toml) | mix | positive, 12 rows | each method in spawned tasks, waited for in order |
| [mix-if-let.cases.toml](mix-if-let.cases.toml) | mix | positive, 12 rows | each method on the value an `if let` takes out |
| [mix-optional-chain.cases.toml](mix-optional-chain.cases.toml) | mix | positive, 10 rows | each method called through `?.`, with a `??` fallback |
| [mix-union-payload.cases.toml](mix-union-payload.cases.toml) | mix | positive, 12 rows | each method on the payload of a union variant, in a `match` |
| [mix-named-default.cases.toml](mix-named-default.cases.toml) | mix | positive, 12 rows | each method in a function called with named arguments and defaults |
| [mix-module-constant-example.cases.toml](mix-module-constant-example.cases.toml) | mix | positive, 12 rows | each method checked by an `example` on a module constant |
| [mix-frozen-list.cases.toml](mix-frozen-list.cases.toml) | mix | positive, 12 rows | each method mapped over a frozen list |
| [mix-match-guard.cases.toml](mix-match-guard.cases.toml) | mix | positive, 5 rows | each method's result matched by arms with guards |
| [mix-while-break.cases.toml](mix-while-break.cases.toml) | mix | positive, 5 rows | each method in the test that breaks a `while` loop |
| [mix-error-try.cases.toml](mix-error-try.cases.toml) | mix | positive, 5 rows | each method in a function that can fail, with `try` and `catch` |
| [mix-block-if.cases.toml](mix-block-if.cases.toml) | mix | positive, 5 rows | each method in a block's last value, graded by an `if` |
| [mix-match-flag.cases.toml](mix-match-flag.cases.toml) | mix | positive, 4 rows | each test of a float as a `match` guard |
| [mix-for-continue.cases.toml](mix-for-continue.cases.toml) | mix | positive, 4 rows | each test of a float choosing which readings a `for` loop keeps |
| [mix-error-catch-continue.cases.toml](mix-error-catch-continue.cases.toml) | mix | positive, 5 rows | each test of a float making a function fail, caught in a loop |
| [conformance: float-and-float32-do-not-mix](../../conformance/02-types/float-and-float32-do-not-mix.kav) | declare | conformance | already a conformance test, linked, not copied |
| [conformance: constants-are-exact](../../conformance/02-types/constants-are-exact.kav) | ops | conformance | already a conformance test, linked, not copied |
| [conformance: floats-give-the-same-bits-everywhere](../../conformance/02-types/floats-give-the-same-bits-everywhere.kav) | ops | conformance | already a conformance test, linked, not copied |
| [ops-whole-literal](ops-whole-literal.kav) | ops | positive | A whole-number literal beside a Float in an operator is one, on either side |
| [conformance: int-of-nan-panics](../../conformance/02-types/int-of-nan-panics.kav) | convert | conformance | already a conformance test, linked, not copied |

`Int8(300.5)` of a known float is a compile error: it is a row of [int/stages-known-convert](../int/stages-known-convert.cases.toml).
