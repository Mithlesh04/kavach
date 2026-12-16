# float.text

`x.text(places: n, thousands: mark)` gives a `Float` or a `Float32` as text for people. With `places` it is rounded from the exact value the float holds and never has an exponent; without, it keeps the digits `String(x)` gives. `NaN` and the infinities stay `NaN`, `inf` and `-inf` ([14.2](../../../../docs/spec/14-standard-library/02-built-in-methods.md)).

| Case | Category | Check | About |
|---|---|---|---|
| [basic-a-distance](basic-a-distance.kav) | basic | positive | text with one place writes a distance rounded to a tenth. |
| n/a | forms | | the forms are the same for every number type: [int/text](../../int/text/README.md) has them |
| n/a | layout | | made by the tool from the other cases |
| n/a | inputs | | its arguments are the same for every number type: [int/text](../../int/text/README.md) has them |
| [types-float32.cases.toml](types-float32.cases.toml) | types | positive, 8 rows | `Float32`: its exact digits, its largest value, an infinity |
| [nest-in-a-template](nest-in-a-template.kav) | nest | positive | A share is worked out and written as a percentage inside a template. |
| [chain-a-mean](chain-a-mean.kav) | chain | positive | The mean of a list, with a default for an empty one, is written with one place. |
| n/a | places | | a method call is an expression: nest, chain and recipes show it in templates, loops and functions |
| n/a | mix | | what it mixes with is the same for every number type: [int/text](../../int/text/README.md) and [decimal/text](../../decimal/text/README.md) have it |
| [edges-not-a-number.cases.toml](edges-not-a-number.cases.toml) | edges | positive, 3 rows | `NaN` and both infinities, whatever the arguments |
| [edges-the-largest-and-smallest](edges-the-largest-and-smallest.kav) | edges | positive | With places, the largest Float is written with all its 309 digits and no exponent, and the smallest one above zero is 0.000. |
| [edges.cases.toml](edges.cases.toml) | edges | positive, 19 rows | what a float holds beside a half, exact halves, zero with no minus sign, 20 places, with and without an exponent |
| [misuse-habits.cases.toml](misuse-habits.cases.toml) | misuse | negative, 5 rows | `toFixed` and `toLocaleString` on `Float`, `Float32` and `Decimal` |
| [fails-places-past-the-most](fails-places-past-the-most.kav) | fails | failure | Places worked out while running past 1,000,000 break text's contract, so the call panics. |
| [recipes-times-of-a-race](recipes-times-of-a-race.kav) | recipes | positive | Race times are listed from the fastest, with two places and the gap to the winner. |
| n/a | stages | | known places out of range are refused for every number type: [int/text](../../int/text/README.md) and conformance have it |
| [conformance: number-text-for-people](../../../conformance/14-standard-library/number-text-for-people.kav) | basic | conformance | floats beside the other number types; linked, not copied |
| [conformance: number-text-places-below-zero-panic](../../../conformance/14-standard-library/number-text-places-below-zero-panic.kav) | fails | conformance | places below 0 on a float; linked, not copied |
