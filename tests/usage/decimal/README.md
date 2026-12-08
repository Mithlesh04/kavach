# decimal

`Decimal` is an exact base-10 number with as many digits as it needs, for money: it has no size limit, and a division that doesn't end keeps 18 digits after the point. `Decimal<digits: d, places: p>` holds at most `d` digits, `p` of them after the point, as SQL's `NUMERIC(d, p)`: arithmetic rounds each result to `p` places, a half away from zero, and a result too big panics. A `Decimal` prints every digit, keeping its scale ([2.1](../../../docs/spec/02-types/01-built-in-types.md), [2.9](../../../docs/spec/02-types/09-generics.md), [1.11](../../../docs/spec/01-basics/11-how-values-are-printed.md)). The methods of a `Decimal` with fixed places are not built yet (2.1): the method cases use a plain `Decimal`, and each `types` case on fixed places is marked `Known-bug`. The scale of a sum, a product or a division that ends is not in the spec yet (2.1), so no case depends on it.

| Item or file | Category or dimension | Cases | About |
|---|---|---|---|
| [limits.cases.toml](limits.cases.toml) | limits | positive, 6 rows | the smallest and largest value of fixed places; a plain `Decimal`'s many digits |
| [limits-past.cases.toml](limits-past.cases.toml) | limits | negative, 4 rows | a literal with too many digits for its places |
| [limits-over.cases.toml](limits-over.cases.toml) | limits | failure, 4 rows | arithmetic past fixed places panics |
| [literals.cases.toml](literals.cases.toml) | literals | positive, 8 rows | negatives, many places and digits, fixed places, text read while compiling |
| [literals-bad.cases.toml](literals-bad.cases.toml) | literals | negative, 4 rows | text that isn't a number, `infinity` |
| [declare.matrix.toml](declare.matrix.toml) | declare | positive, matrix | `let` and `const`, every spelling, with the type written or by conversion |
| [declare-apart.cases.toml](declare-apart.cases.toml) | declare | negative, 6 rows | plain and fixed places are other types; no conversion to or from floats |
| [convert.cases.toml](convert.cases.toml) | convert | positive, 9 rows | to every other number type and to text |
| [convert-in.cases.toml](convert-in.cases.toml) | convert | positive, 6 rows | from other number types, exactly |
| [convert-places.cases.toml](convert-places.cases.toml) | convert | positive, 7 rows | into fixed places, rounding a half away from zero |
| [convert-past.cases.toml](convert-past.cases.toml) | convert | failure, 4 rows | a value that doesn't fit panics |
| [convert-text.cases.toml](convert-text.cases.toml) | convert | positive, 6 rows | read from text, keeping its scale, or the fallback |
| [convert-to-text.cases.toml](convert-to-text.cases.toml) | convert | positive, 5 rows | `String(d)` keeps the scale |
| [ops.cases.toml](ops.cases.toml) | ops | positive, 12 rows | exact arithmetic and order; fixed places round each result |
| [ops-bad.cases.toml](ops-bad.cases.toml) | ops | negative, 6 rows | `**`, bit operators, and mixed types |
| [stages-places-known.cases.toml](stages-places-known.cases.toml) | stages | negative, 3 rows | a literal beside an operator that doesn't fit fixed places is refused while compiling |
| [stages-places-running.cases.toml](stages-places-running.cases.toml) | stages | positive, 3 rows | the same kind of result worked out while running is rounded; one too big panics, as in [limits-over.cases.toml](limits-over.cases.toml) |
| [stages-same.cases.toml](stages-same.cases.toml) | stages | positive, 6 rows | each method gives the same from a known constant and a parameter |
| [stages-known.cases.toml](stages-known.cases.toml) | stages | negative, 4 rows | `…` on known values always panics, so the compiler refuses it; worked out while running, it panics (the … row) (Known-bug) |
| [round/](round/README.md) | method | 10 cases | `d.round(places)` |
| [round-even/](round-even/README.md) | method | 10 cases | `d.round_even(places)` |
| [abs/](abs/README.md) | method | 11 cases | `d.abs()` |
| [min/](min/README.md) | method | 11 cases | `d.min(e)` |
| [max/](max/README.md) | method | 11 cases | `d.max(e)` |
| [clamp/](clamp/README.md) | method | 13 cases | `d.clamp(lo, hi)` |
| [conformance: decimal-has-no-size-limit](../../conformance/02-types/decimal-has-no-size-limit.kav) | limits | conformance | already a conformance test, linked, not copied |
| [conformance: decimal-arithmetic-is-exact-while-running](../../conformance/02-types/decimal-arithmetic-is-exact-while-running.kav) | ops | conformance | already a conformance test, linked, not copied |
| [conformance: decimal-remainder-keeps-the-sign](../../conformance/02-types/decimal-remainder-keeps-the-sign.kav) | ops | conformance | already a conformance test, linked, not copied |
| [conformance: decimal-places-round-each-result](../../conformance/02-types/decimal-places-round-each-result.kav) | ops | conformance | already a conformance test, linked, not copied |
| [conformance: decimal-places-panic-past-their-digits](../../conformance/02-types/decimal-places-panic-past-their-digits.kav) | ops | conformance | already a conformance test, linked, not copied |
| [ops-zero.cases.toml](ops-zero.cases.toml) | ops | failure, 2 rows | … divided by a zero worked out while running panics, as for whole numbers |
| [conformance: decimal-places-are-at-most-its-digits](../../conformance/02-types/decimal-places-are-at-most-its-digits.kav) | declare | conformance | already a conformance test, linked, not copied |
| [conformance: a-literal-that-does-not-fit-decimal-places-is-an-error](../../conformance/02-types/a-literal-that-does-not-fit-decimal-places-is-an-error.kav) | literals | conformance | already a conformance test, linked, not copied |
| [conformance: a-conversion-into-decimal-places-rounds-or-panics](../../conformance/02-types/a-conversion-into-decimal-places-rounds-or-panics.kav) | convert | conformance | already a conformance test, linked, not copied |
| [conformance: try-into-decimal-places-fails-with-a-size-error](../../conformance/02-types/try-into-decimal-places-fails-with-a-size-error.kav) | convert | conformance | already a conformance test, linked, not copied |
| [conformance: text-converts-to-decimal-keeping-its-digits](../../conformance/02-types/text-converts-to-decimal-keeping-its-digits.kav) | convert | conformance | already a conformance test, linked, not copied |
| [conformance: decimal-text-past-the-exponent-limit-fails](../../conformance/02-types/decimal-text-past-the-exponent-limit-fails.kav) | convert | conformance | already a conformance test, linked, not copied |
| [conformance: decimal-and-float-do-not-mix](../../conformance/02-types/decimal-and-float-do-not-mix.kav) | declare | conformance | already a conformance test, linked, not copied |
| [conformance: decimals-print-every-digit-they-keep](../../conformance/01-basics/decimals-print-every-digit-they-keep.kav) | literals | conformance | already a conformance test, linked, not copied |
| [conformance: decimal-literal-from-context](../../conformance/01-basics/decimal-literal-from-context.kav) | literals | conformance | already a conformance test, linked, not copied |
