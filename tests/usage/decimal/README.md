# decimal

`Decimal` is an exact base-10 number with as many digits as it needs, for money: it has no size limit, and a division that doesn't end keeps 18 digits after the point. `Decimal<digits: d, places: p>` holds at most `d` digits, `p` of them after the point, as SQL's `NUMERIC(d, p)`: arithmetic rounds each result to `p` places, a half away from zero, and a result too big panics. A `Decimal` prints every digit, keeping its scale ([2.1](../../../docs/spec/02-types/01-built-in-types.md), [2.9](../../../docs/spec/02-types/09-generics.md), [1.11](../../../docs/spec/01-basics/11-how-values-are-printed.md)). A `Decimal` with fixed places has `abs`, `min`, `max` and `clamp`, each giving that type; its other methods are not built yet (2.1), so the other method cases use a plain `Decimal`. The scale of a sum, a product or a division that ends is not in the spec yet (2.1), so no case depends on it.

| Item or file | Category or dimension | Cases | About |
|---|---|---|---|
| [limits.cases.toml](limits.cases.toml) | limits | positive, 11 rows | the smallest and largest value of fixed places, from 1 digit to 40, past the fast 38-digit form; a plain `Decimal`'s many digits |
| [limits-past.cases.toml](limits-past.cases.toml) | limits | negative, 10 rows | a literal with too many digits or places, at each edge of `digits` and `places` |
| [limits-over.cases.toml](limits-over.cases.toml) | limits | failure, 9 rows | arithmetic past fixed places panics, from 1 digit to 40 |
| [literals.cases.toml](literals.cases.toml) | literals | positive, 8 rows | negatives, many places and digits, fixed places, text read while compiling |
| [literals-bad.cases.toml](literals-bad.cases.toml) | literals | negative, 4 rows | text that isn't a number, `infinity` |
| [declare.matrix.toml](declare.matrix.toml) | declare | positive, matrix | `let` and `const`, every spelling, with the type written or by conversion |
| [declare-places.cases.toml](declare-places.cases.toml) | declare | positive, 4 rows | `digits` and `places` given as constants known while compiling |
| [declare-places-refused.cases.toml](declare-places-refused.cases.toml) | declare | negative, 6 rows | `digits` past 1 to 65,535, `places` past 0 to `digits` |
| [declare-apart.cases.toml](declare-apart.cases.toml) | declare | negative, 6 rows | plain and fixed places are other types; no conversion to or from floats |
| [convert.cases.toml](convert.cases.toml) | convert | positive, 9 rows | to every other number type and to text |
| [convert-in.cases.toml](convert-in.cases.toml) | convert | positive, 6 rows | from other number types, exactly |
| [convert-places.cases.toml](convert-places.cases.toml) | convert | positive, 7 rows | into fixed places, rounding a half away from zero |
| [convert-places-from.cases.toml](convert-places-from.cases.toml) | convert | positive, rows from values | every whole-number, float and decimal type into 40 digits with 2 places, with no rounding |
| [convert-places-to.cases.toml](convert-places-to.cases.toml) | convert | positive, 11 rows | fixed places into other places, whole numbers of each kind, floats and text |
| [convert-past.cases.toml](convert-past.cases.toml) | convert | failure, 4 rows | a value that doesn't fit panics |
| [convert-text.cases.toml](convert-text.cases.toml) | convert | positive, 6 rows | read from text, keeping its scale, or the fallback |
| [convert-to-text.cases.toml](convert-to-text.cases.toml) | convert | positive, 5 rows | `String(d)` keeps the scale |
| [ops.cases.toml](ops.cases.toml) | ops | positive, 12 rows | exact arithmetic and order; fixed places round each result |
| [ops-places.matrix.toml](ops-places.matrix.toml) | ops | positive, full | arithmetic and order on fixed places from 3 digits to 40 |
| [ops-bad.cases.toml](ops-bad.cases.toml) | ops | negative, 6 rows | `**`, bit operators, and mixed types |
| [stages-places-known.cases.toml](stages-places-known.cases.toml) | stages | negative, 3 rows | a literal beside an operator that doesn't fit fixed places is refused while compiling |
| [stages-places-running.cases.toml](stages-places-running.cases.toml) | stages | positive, 3 rows | the same kind of result worked out while running is rounded; one too big panics, as in [limits-over.cases.toml](limits-over.cases.toml) |
| [stages-same.cases.toml](stages-same.cases.toml) | stages | positive, 6 rows | each method gives the same from a known constant and a parameter |
| [stages-known.cases.toml](stages-known.cases.toml) | stages | negative, 4 rows | `…` on known values always panics, so the compiler refuses it; worked out while running, it panics (the … row) |
| [round/](round/README.md) | method | 10 cases | `d.round(places)` |
| [round-even/](round-even/README.md) | method | 10 cases | `d.round_even(places)` |
| [abs/](abs/README.md) | method | 11 cases | `d.abs()` |
| [min/](min/README.md) | method | 11 cases | `d.min(e)` |
| [max/](max/README.md) | method | 11 cases | `d.max(e)` |
| [clamp/](clamp/README.md) | method | 13 cases | `d.clamp(lo, hi)` |
| [text/](text/README.md) | method | 34 cases | a number as text for people, with places and thousands marks |
| [conformance: decimal-has-no-size-limit](../../conformance/02-types/decimal-has-no-size-limit.kav) | limits | conformance | already a conformance test, linked, not copied |
| [conformance: decimal-arithmetic-is-exact-while-running](../../conformance/02-types/decimal-arithmetic-is-exact-while-running.kav) | ops | conformance | already a conformance test, linked, not copied |
| [conformance: decimal-remainder-keeps-the-sign](../../conformance/02-types/decimal-remainder-keeps-the-sign.kav) | ops | conformance | already a conformance test, linked, not copied |
| [conformance: decimal-places-round-each-result](../../conformance/02-types/decimal-places-round-each-result.kav) | ops | conformance | already a conformance test, linked, not copied |
| [conformance: decimal-places-panic-past-their-digits](../../conformance/02-types/decimal-places-panic-past-their-digits.kav) | ops | conformance | already a conformance test, linked, not copied |
| [ops-zero.cases.toml](ops-zero.cases.toml) | ops | failure, 2 rows | … divided by a zero worked out while running panics, as for whole numbers |
| [mix-record-method.cases.toml](mix-record-method.cases.toml) | mix | positive, 6 rows | each method inside a method of a record |
| [mix-dict-of-tuples.cases.toml](mix-dict-of-tuples.cases.toml) | mix | positive, 6 rows | each method's result in a tuple, in a dict built in a `for` loop |
| [mix-lambda-closure.cases.toml](mix-lambda-closure.cases.toml) | mix | positive, 6 rows | each method in a lambda that keeps a copy of a local |
| [mix-spawn-wait.cases.toml](mix-spawn-wait.cases.toml) | mix | positive, 6 rows | each method in spawned tasks, waited for in order |
| [mix-if-let.cases.toml](mix-if-let.cases.toml) | mix | positive, 6 rows | each method on the value an `if let` takes out |
| [mix-optional-chain.cases.toml](mix-optional-chain.cases.toml) | mix | positive, 6 rows | each method called through `?.`, with a `??` fallback |
| [mix-union-payload.cases.toml](mix-union-payload.cases.toml) | mix | positive, 6 rows | each method on the payload of a union variant, in a `match` |
| [mix-named-default.cases.toml](mix-named-default.cases.toml) | mix | positive, 6 rows | each method in a function called with named arguments and defaults |
| [mix-module-constant-example.cases.toml](mix-module-constant-example.cases.toml) | mix | positive, 6 rows | each method checked by an `example` on a module constant |
| [mix-frozen-list.cases.toml](mix-frozen-list.cases.toml) | mix | positive, 6 rows | each method mapped over a frozen list |
| [mix-match-guard.cases.toml](mix-match-guard.cases.toml) | mix | positive, 6 rows | each method's result matched by arms with guards |
| [mix-while-break.cases.toml](mix-while-break.cases.toml) | mix | positive, 6 rows | each method in the test that breaks a `while` loop |
| [mix-error-try.cases.toml](mix-error-try.cases.toml) | mix | positive, 6 rows | each method in a function that can fail, with `try` and `catch` |
| [mix-block-if.cases.toml](mix-block-if.cases.toml) | mix | positive, 6 rows | each method in a block's last value, graded by an `if` |
| [conformance: decimal-places-are-at-most-its-digits](../../conformance/02-types/decimal-places-are-at-most-its-digits.kav) | declare | conformance | already a conformance test, linked, not copied |
| [conformance: a-literal-that-does-not-fit-decimal-places-is-an-error](../../conformance/02-types/a-literal-that-does-not-fit-decimal-places-is-an-error.kav) | literals | conformance | already a conformance test, linked, not copied |
| [conformance: a-conversion-into-decimal-places-rounds-or-panics](../../conformance/02-types/a-conversion-into-decimal-places-rounds-or-panics.kav) | convert | conformance | already a conformance test, linked, not copied |
| [conformance: try-into-decimal-places-fails-with-a-size-error](../../conformance/02-types/try-into-decimal-places-fails-with-a-size-error.kav) | convert | conformance | already a conformance test, linked, not copied |
| [conformance: text-converts-to-decimal-keeping-its-digits](../../conformance/02-types/text-converts-to-decimal-keeping-its-digits.kav) | convert | conformance | already a conformance test, linked, not copied |
| [conformance: decimal-text-past-the-exponent-limit-fails](../../conformance/02-types/decimal-text-past-the-exponent-limit-fails.kav) | convert | conformance | already a conformance test, linked, not copied |
| [conformance: decimal-and-float-do-not-mix](../../conformance/02-types/decimal-and-float-do-not-mix.kav) | declare | conformance | already a conformance test, linked, not copied |
| [conformance: decimals-print-every-digit-they-keep](../../conformance/01-basics/decimals-print-every-digit-they-keep.kav) | literals | conformance | already a conformance test, linked, not copied |
| [conformance: decimal-literal-from-context](../../conformance/01-basics/decimal-literal-from-context.kav) | literals | conformance | already a conformance test, linked, not copied |
