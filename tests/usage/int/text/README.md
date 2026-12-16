# int.text

`x.text(places: n, thousands: mark)` gives a number as text for people: `n` digits after the point, rounded a half away from zero, and `mark` between each three digits before it. Either may be left out. This folder has every form, with whole numbers; [decimal/text](../../decimal/text/README.md), [float/text](../../float/text/README.md) and [bigint/text](../../bigint/text/README.md) have what differs for those types ([14.2](../../../../docs/spec/14-standard-library/02-built-in-methods.md)).

| Case | Category | Check | About |
|---|---|---|---|
| [basic-a-citys-people](basic-a-citys-people.kav) | basic | positive | text with a thousands mark writes a whole number the way a report shows it. |
| [forms.cases.toml](forms.cases.toml) | forms | positive, 8 rows | neither argument, one, both, in either order, by place |
| n/a | layout | | made by the tool from the other cases |
| [inputs.cases.toml](inputs.cases.toml) | inputs | positive, 8 rows | constants, a changed `let`, a call, a dict entry with `??`, a mark of two characters, a narrow space, an empty mark, an expression |
| [types-smallest-and-largest.cases.toml](types-smallest-and-largest.cases.toml) | types | positive, 15 rows | each whole-number type's smallest and largest value |
| [nest.cases.toml](nest.cases.toml) | nest | positive, 5 rows | in a template, a `map`, a list, another method's argument, its own argument |
| [chain.cases.toml](chain.cases.toml) | chain | positive, 5 rows | then `pad_left`, `replace`, `split`, `len`, `+` |
| [places.cases.toml](places.cases.toml) | places | positive, 6 rows | a module constant, a loop, a method, a task, a `match` arm, a default argument |
| [mix.cases.toml](mix.cases.toml) | mix | positive, 7 rows | `?.`, `if let`, sums per key, a union's payload, `try`, a frozen record, a `Decimal` made from it |
| [edges-the-most-places](edges-the-most-places.kav) | edges | positive | The most places text takes is 1,000,000, so the text of 5 is then its digit, the point and a million zeros. |
| [edges.cases.toml](edges.cases.toml) | edges | positive, 11 rows | zero, 3 to 7 digits, minus signs, no places, marks only before the point |
| [misuse.cases.toml](misuse.cases.toml) | misuse | negative, 7 rows | places of another type, a mark in the first place, a name or a third argument it lacks, the result as a number, on text |
| [fails.cases.toml](fails.cases.toml) | fails | failure, 4 rows | places below 0 or past 1,000,000, worked out while running |
| [recipes-cities-by-people](recipes-cities-by-people.kav) | recipes | positive | A report lists cities from the largest down, their numbers with thousands marks, lined up on the right. |
| [recipes-numbers-for-each-country](recipes-numbers-for-each-country.kav) | recipes | positive | One number is shown with the thousands mark each country uses, from a dict of marks. |
| [stages-known-places.cases.toml](stages-known-places.cases.toml) | stages | negative, 2 rows | the same places in a constant |
| [conformance: number-text-for-people](../../../conformance/14-standard-library/number-text-for-people.kav) | basic | conformance | every number type, side by side; linked, not copied |
| [conformance: number-text-known-bad-places-is-an-error](../../../conformance/14-standard-library/number-text-known-bad-places-is-an-error.kav) | misuse | conformance | known places out of range, a `Char` mark, `toFixed`, `toLocaleString`; linked, not copied |
