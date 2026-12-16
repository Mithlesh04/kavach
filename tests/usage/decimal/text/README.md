# decimal.text

`d.text(places: n, thousands: mark)` gives a `Decimal` as text for people. It is rounded from the digits written, a half away from zero, as `round` does, and without `places` it keeps its scale. The text has no limit of digits, also for `Decimal<digits: d, places: p>` ([14.2](../../../../docs/spec/14-standard-library/02-built-in-methods.md)).

| Case | Category | Check | About |
|---|---|---|---|
| [basic-a-price](basic-a-price.kav) | basic | positive | text with 2 places writes a price with its cents, adding the zero that is missing. |
| n/a | forms | | the forms are the same for every number type: [int/text](../../int/text/README.md) has them |
| n/a | layout | | made by the tool from the other cases |
| n/a | inputs | | its arguments are the same for every number type: [int/text](../../int/text/README.md) has them |
| [types-fixed-places.cases.toml](types-fixed-places.cases.toml) | types | positive, 8 rows | `Decimal<digits: d, places: p>`: both ends, rounded past its digits, more places than it has |
| [nest-half-even-first](nest-half-even-first.kav) | nest | positive | text rounds a half away from zero; for the accountants' rule, round_even goes first and text finds nothing left to round. |
| [chain-a-total-of-a-bill](chain-a-total-of-a-bill.kav) | chain | positive | The sum of a bill's prices is written with two places and padded, in one chain. |
| n/a | places | | a method call is an expression: nest, chain and recipes show it in templates, loops and functions |
| [mix.cases.toml](mix.cases.toml) | mix | positive, 4 rows | a frozen list, an optional field, a closure over the places, a plus sign added by an `if` |
| [edges.cases.toml](edges.cases.toml) | edges | positive, 14 rows | halves both ways, rounding that brings a new mark, zero with no minus sign, the kept scale, 41 digits |
| [misuse-result-kept-as-a-decimal](misuse-result-kept-as-a-decimal.kav) | misuse | negative | text gives a String, so its result can't be kept as a Decimal; round gives a rounded Decimal. |
| [fails-places-from-a-setting](fails-places-from-a-setting.kav) | fails | failure | Places worked out while running that come out below 0 break text's contract, so the call panics. |
| [recipes-amounts-in-three-currencies](recipes-amounts-in-three-currencies.kav) | recipes | positive | Each currency is written with its own number of places and its own thousands mark. |
| [recipes-an-invoice](recipes-an-invoice.kav) | recipes | positive | An invoice shows each line's amount, the tax and the total with two places and thousands marks, lined up on the right. |
| [stages-known-negative-places](stages-known-negative-places.kav) | stages | negative | A places of -1 written in the code always breaks text's `require`, so the call is refused while compiling; worked out while running, it panics. |
| [conformance: number-text-for-people](../../../conformance/14-standard-library/number-text-for-people.kav) | basic | conformance | `Decimal`s beside the other number types; linked, not copied |
