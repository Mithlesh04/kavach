# std.time.is_leap_year

`time.is_leap_year(year: Int) -> Bool`: the Gregorian rule for every year: divisible by 4, except centuries not divisible by 400. Spec [14.4](../../../../docs/spec/14-standard-library/04-time.md#dates-and-times-of-day).

| Case | Category | Check | About |
|---|---|---|---|
| [basic-2028](basic-2028.kav) | basic | positive | 2028 |
| n/a | forms | | one way to write it: a function of the module with one argument |
| n/a | layout | | made by the tool from other cases |
| [inputs-a-field-and-an-expression](inputs-a-field-and-an-expression.kav) | inputs | positive | a `Date`'s field, an expression |
| n/a | types | | it takes an `Int` and gives a `Bool` |
| [nest-days-in-a-year](nest-days-in-a-year.kav) | nest | positive | inside an `if` expression |
| [chain-count-in-a-century](chain-count-in-a-century.kav) | chain | positive | counted over a range |
| [places-a-module-constant](places-a-module-constant.kav) | places | positive | a module constant |
| [mix-a-guard-in-a-match](mix-a-guard-in-a-match.kav) | mix | positive | the guard of a `match` arm |
| [mix-a-filter-with-an-example.cases.toml](mix-a-filter-with-an-example.cases.toml) | mix | positive, 5 rows | a range's filter in a function with an `example`, checked by `kavach test` |
| [edges.cases.toml](edges.cases.toml) | edges | positive, 5 rows | years 1, 4, 100, 400, 9999 |
| [misuse-a-date-for-a-year](misuse-a-date-for-a-year.kav) | misuse | negative | a `Date` is refused |
| n/a | fails | | every year gives an answer |
| [recipes-the-next-leap-year](recipes-the-next-leap-year.kav) | recipes | positive | the next leap year |
| [recipes-leap-years-around-1900](recipes-leap-years-around-1900.kav) | recipes | positive | the leap years 1896 to 1912, without 1900 |
| [recipes-days-in-many-years](recipes-days-in-many-years.kav) | recipes | positive | days in 4 years and in 400 |
| n/a | stages | | no stage changes the result: it has no `require` and does nothing at build time |

1600, 1900, 2000 and 2100: conformance [leap-years-and-month-lengths](../../../conformance/14-standard-library/leap-years-and-month-lengths.kav).
