# std.time.Date

A day of the calendar, with no time and no zone: `time.Date(year:, month:, day:)`, months 1 to 12, the Gregorian calendar for every year. A date that can't exist breaks its invariant. Spec [14.4](../../../../docs/spec/14-standard-library/04-time.md#dates-and-times-of-day).

| Case | Category | Check | About |
|---|---|---|---|
| [basic-make-a-day](basic-make-a-day.kav) | basic | positive | made, then printed as ISO and as a record |
| [forms-the-type-named-by-use](forms-the-type-named-by-use.kav) | forms | positive | `Date(...)` after `use std.time.{Date}` |
| n/a | layout | | made by the tool from other cases |
| [inputs-fields-from-variables-and-calls](inputs-fields-from-variables-and-calls.kav) | inputs | positive | fields from a variable, an expression and a call |
| n/a | types | | its fields are `Int`s only |
| [nest-in-a-method-call](nest-in-a-method-call.kav) | nest | positive | made and used in one expression |
| [chain-move-then-write](chain-move-then-write.kav) | chain | positive | `add_months`, then `add_days`, then `iso` |
| [places-a-module-constant](places-a-module-constant.kav) | places | positive | a module constant |
| [mix-a-field-of-a-record](mix-a-field-of-a-record.kav) | mix | positive | a field of a user's record, printed |
| [mix-an-optional-from-a-checked-maker.cases.toml](mix-an-optional-from-a-checked-maker.cases.toml) | mix | positive, 8 rows | made only after checks in a function giving `Date?`, read with `?.`, `??` and `if let` |
| [edges.cases.toml](edges.cases.toml) | edges | positive, 5 rows | year 1, year 9999, leap days, a 30-day month |
| [misuse-month-as-a-name](misuse-month-as-a-name.kav) | misuse | negative | a month written as text |
| [fails.cases.toml](fails.cases.toml) | fails | failure, 5 rows | February 29 1900, April 31, day 0, month 13, day 32 |
| [recipes-first-day-of-each-quarter](recipes-first-day-of-each-quarter.kav) | recipes | positive | the first day of each quarter |
| [recipes-birthdays-this-month](recipes-birthdays-this-month.kav) | recipes | positive | November birthdays in day order, with ages |
| [recipes-a-date-from-form-fields](recipes-a-date-from-form-fields.kav) | recipes | positive | three text fields checked before a `Date` is made |
| [conformance: impossible-dates-cannot-be-made](../../../conformance/14-standard-library/impossible-dates-cannot-be-made.kav) | stages | conformance | a known impossible day still panics while running: 7.7 checks `require`s, not invariants |
