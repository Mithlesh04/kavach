# std.text.find_float

`text.find_float(s: String) -> Float?`: the first number, with its fraction (one `.` and more digits) if it has one, or `none`: `"3 kg"` gives `3.0`. Spec [14.9](../../../../docs/spec/14-standard-library/09-text-and-collections.md).

Conformance: [text-finds-numbers](../../../conformance/14-standard-library/text-finds-numbers.kav), [text-finds-numbers-after-any-letter](../../../conformance/14-standard-library/text-finds-numbers-after-any-letter.kav), [text-finds-the-smallest-int](../../../conformance/14-standard-library/text-finds-the-smallest-int.kav).

| Case | Category | Check | About |
|---|---|---|---|
| [basic-price](basic-price.kav) | basic | positive | find_float gives the first number with its fraction. |
| [forms-named-argument.cases.toml](../forms-named-argument.cases.toml) | forms | positive, 1 row | the text passed by position and by name, as `s:`: row `find_float` |
| n/a | layout | | made by the tool from the other cases (format.md); no line break changes what the call means |
| [inputs-parameter](inputs-parameter.kav) | inputs | positive | find_float reads a parameter, with a default when it holds no number. |
| n/a | types | | takes one `String` and gives one fixed type (14.9); it has no type parameter |
| [nest-in-arithmetic](nest-in-arithmetic.kav) | nest | positive | find_float's number is doubled inside arithmetic. |
| [chain-after-replace](chain-after-replace.kav) | chain | positive | find_float reads text where replace turned a decimal comma into a dot. |
| [places-in-a-for-loop.cases.toml](../places-in-a-for-loop.cases.toml) | places | positive, 1 row | called on each line inside a `for` loop: row `find_float` |
| [mix-in-a-record.cases.toml](../mix-in-a-record.cases.toml) | mix | positive, 1 row | a record's field holds the result, and prints inside the record: row `find_float` |
| [mix-optionals-in-loops-records-and-defaults.cases.toml](mix-optionals-in-loops-records-and-defaults.cases.toml) | mix | positive, 6 rows | if let and if over lines, match arms with a guard, max_by, an optional record field, a dict's values, a default argument |
| [edges.cases.toml](edges.cases.toml) | edges | positive, 4 rows | one row per case; each row says what it shows |
| [misuse-optional-as-float](misuse-optional-as-float.kav) | misuse | negative | find_float gives a Float?, so it needs a default where a Float is wanted. |
| n/a | fails | | can't fail: it gives a value, or `none`, for any text (14.9) |
| [recipes-total-a-receipt](recipes-total-a-receipt.kav) | recipes | positive | Add up the prices written on the lines of a receipt. |
| [recipes-average-readings](recipes-average-readings.kav) | recipes | positive | Average the temperatures in a sensor log, skipping lines that hold no number. |
| [recipes-cheapest-listing](recipes-cheapest-listing.kav) | recipes | positive | Order shop listings by the price written in their text, leaving out those without one. |
| n/a | stages | | 14.9 checks no literal while compiling, so a literal and text from outside give the same result at every stage |
