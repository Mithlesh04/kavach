# bigint

`BigInt` holds a whole number of any size. It takes `+ - * / % **`, comparisons and `==`, and prints as its digits. `BigInt(n)` makes one from any number, and a literal takes the type its place expects; a constant past `Int` with no type written is a `BigInt` ([2.1](../../../docs/spec/02-types/01-built-in-types.md), [1.7](../../../docs/spec/01-basics/07-literals.md)). It has no smallest or largest value, so the `limits` dimension has no refused rows: a `BigInt` too big for another type is in [int/convert-past.cases.toml](../int/convert-past.cases.toml).

| Item or file | Category or dimension | Cases | About |
|---|---|---|---|
| [limits.cases.toml](limits.cases.toml) | limits | positive, 5 rows | zero, past `Int` and `UInt64`, 41 digits |
| [literals.cases.toml](literals.cases.toml) | literals | positive, 7 rows | hex, binary, grouped digits, constants, text read while compiling |
| [literals-bad.cases.toml](literals-bad.cases.toml) | literals | negative, 4 rows | a fraction, text that isn't a whole number, `infinity` |
| [declare.matrix.toml](declare.matrix.toml) | declare | positive, matrix | `let` and `const`, with the type written, by conversion, or from a literal past `Int` |
| [declare-apart.cases.toml](declare-apart.cases.toml) | declare | negative, 6 rows | no implicit conversion to or from other whole numbers |
| [convert.cases.toml](convert.cases.toml) | convert | positive, 11 rows | to every other number type and to text |
| [convert-in.cases.toml](convert-in.cases.toml) | convert | positive, 7 rows | from whole numbers, floats and `Decimal`s |
| [convert-text.cases.toml](convert-text.cases.toml) | convert | positive, 4 rows | read from text, or the fallback |
| [ops.cases.toml](ops.cases.toml) | ops | positive, 9 rows | arithmetic past 64 bits, `**`, comparisons |
| [ops-fails.cases.toml](ops-fails.cases.toml) | ops | failure, 2 rows | a remainder by zero, a negative power |
| [ops-mixed.cases.toml](ops-mixed.cases.toml) | ops | negative, 4 rows | a `BigInt` with another number type |
| [stages-untyped.cases.toml](stages-untyped.cases.toml) | stages | positive, 3 rows | a constant past `Int` with no type written is a `BigInt` |
| [stages-typed.cases.toml](stages-typed.cases.toml) | stages | negative, 3 rows | the same constant with a type written is refused while compiling |
| [stages-running.cases.toml](stages-running.cases.toml) | stages | failure, 3 rows | the same arithmetic on `Int`s worked out while running panics |
| [stages-same.cases.toml](stages-same.cases.toml) | stages | positive, 4 rows | each method gives the same from a known constant and a parameter |
| [stages-known.cases.toml](stages-known.cases.toml) | stages | negative, 2 rows | `total … 0` on a known BigInt always panics, so the compiler refuses it; worked out while running, it panics (ops-fails) |
| [mix-record-method.cases.toml](mix-record-method.cases.toml) | mix | positive, 4 rows | each method inside a method of a record |
| [mix-dict-of-tuples.cases.toml](mix-dict-of-tuples.cases.toml) | mix | positive, 4 rows | each method's result in a tuple, in a dict built in a `for` loop |
| [mix-lambda-closure.cases.toml](mix-lambda-closure.cases.toml) | mix | positive, 4 rows | each method in a lambda that keeps a copy of a local |
| [mix-spawn-wait.cases.toml](mix-spawn-wait.cases.toml) | mix | positive, 4 rows | each method in spawned tasks, waited for in order |
| [mix-if-let.cases.toml](mix-if-let.cases.toml) | mix | positive, 4 rows | each method on the value an `if let` takes out |
| [mix-optional-chain.cases.toml](mix-optional-chain.cases.toml) | mix | positive, 4 rows | each method called through `?.`, with a `??` fallback |
| [mix-union-payload.cases.toml](mix-union-payload.cases.toml) | mix | positive, 4 rows | each method on the payload of a union variant, in a `match` |
| [mix-named-default.cases.toml](mix-named-default.cases.toml) | mix | positive, 4 rows | each method in a function called with named arguments and defaults |
| [mix-module-constant-example.cases.toml](mix-module-constant-example.cases.toml) | mix | positive, 4 rows | each method checked by an `example` on a module constant |
| [mix-frozen-list.cases.toml](mix-frozen-list.cases.toml) | mix | positive, 4 rows | each method mapped over a frozen list |
| [mix-match-guard.cases.toml](mix-match-guard.cases.toml) | mix | positive, 4 rows | each method's result matched by arms with guards |
| [mix-while-break.cases.toml](mix-while-break.cases.toml) | mix | positive, 4 rows | each method in the test that breaks a `while` loop |
| [mix-error-try.cases.toml](mix-error-try.cases.toml) | mix | positive, 4 rows | each method in a function that can fail, with `try` and `catch` |
| [mix-block-if.cases.toml](mix-block-if.cases.toml) | mix | positive, 4 rows | each method in a block's last value, graded by an `if` |
| [abs/](abs/README.md) | method | 10 cases | `b.abs()` |
| [min/](min/README.md) | method | 10 cases | `b.min(c)` |
| [max/](max/README.md) | method | 10 cases | `b.max(c)` |
| [clamp/](clamp/README.md) | method | 12 cases | `b.clamp(lo, hi)` |
| [text/](text/README.md) | method | 8 cases | a number as text for people, with places and thousands marks |
| [conformance: bigint-arithmetic](../../conformance/02-types/bigint-arithmetic.kav) | ops | conformance | already a conformance test, linked, not copied |
| [conformance: bigint-holds-huge-values](../../conformance/02-types/bigint-holds-huge-values.kav) | limits | conformance | already a conformance test, linked, not copied |
| [conformance: bigint-holds-very-large-values](../../conformance/02-types/bigint-holds-very-large-values.kav) | limits | conformance | already a conformance test, linked, not copied |
| [conformance: big-constants-are-bigint](../../conformance/02-types/big-constants-are-bigint.kav) | literals | conformance | already a conformance test, linked, not copied |
| [conformance: bigint-and-int-do-not-mix](../../conformance/02-types/bigint-and-int-do-not-mix.kav) | declare | conformance | already a conformance test, linked, not copied |
| [conformance: bigint-division-by-zero-panics](../../conformance/02-types/bigint-division-by-zero-panics.kav) | ops | conformance | already a conformance test, linked, not copied |
| [conformance: a-bigint-too-big-for-int-panics](../../conformance/02-types/a-bigint-too-big-for-int-panics.kav) | convert | conformance | already a conformance test, linked, not copied |
| [conformance: whole-numbers-convert-exactly-between-types](../../conformance/02-types/whole-numbers-convert-exactly-between-types.kav) | convert | conformance | already a conformance test, linked, not copied |
| [conformance: text-converts-to-decimal-keeping-its-digits](../../conformance/02-types/text-converts-to-decimal-keeping-its-digits.kav) | convert | conformance | already a conformance test, linked, not copied |
