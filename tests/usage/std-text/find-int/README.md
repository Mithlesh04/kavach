# std.text.find_int

`text.find_int(s: String) -> Int?`: the first whole number written inside `s`, or `none`. A `-` just before the digits is its sign unless it follows a letter or digit; any other mark ends a number. Spec [14.9](../../../../docs/spec/14-standard-library/09-text-and-collections.md).

Conformance: [text-finds-numbers](../../../conformance/14-standard-library/text-finds-numbers.kav), [text-finds-numbers-after-any-letter](../../../conformance/14-standard-library/text-finds-numbers-after-any-letter.kav), [text-finds-the-smallest-int](../../../conformance/14-standard-library/text-finds-the-smallest-int.kav).

| Case | Category | Check | About |
|---|---|---|---|
| [basic-first-number](basic-first-number.kav) | basic | positive | find_int gives the first whole number written inside text. |
| [forms-named-argument.cases.toml](../forms-named-argument.cases.toml) | forms | positive, 1 row | the text passed by position and by name, as `s:`: row `find_int` |
| n/a | layout | | made by the tool from the other cases (format.md); no line break changes what the call means |
| [inputs-parameter](inputs-parameter.kav) | inputs | positive | find_int reads a parameter, with a default when it holds no number. |
| n/a | types | | takes one `String` and gives one fixed type (14.9); it has no type parameter |
| [nest-in-arithmetic](nest-in-arithmetic.kav) | nest | positive | find_int's number is added to inside arithmetic. |
| [chain-after-slice](chain-after-slice.kav) | chain | positive | find_int reads the text a slice gives. |
| [places-in-a-lambda](places-in-a-lambda.kav) | places | positive | find_int runs inside a map's lambda. |
| [places-in-a-for-loop.cases.toml](../places-in-a-for-loop.cases.toml) | places | positive, 1 row | called on each line inside a `for` loop: row `find_int` |
| [mix-in-a-record.cases.toml](../mix-in-a-record.cases.toml) | mix | positive, 1 row | a record's field holds the result, and prints inside the record: row `find_int` |
| [mix-optionals-in-loops-and-records.cases.toml](mix-optionals-in-loops-and-records.cases.toml) | mix | positive, 6 rows | if let over lines, match arms with a guard, a dict's values, filter and find, example lines, a record method |
| [edges.cases.toml](edges.cases.toml) | edges | positive, 7 rows | one row per case; each row says what it shows |
| [misuse-number-argument](misuse-number-argument.kav) | misuse | negative | find_int reads text, not a number. |
| n/a | fails | | can't fail: it gives a value, or `none`, for any text (14.9) |
| [recipes-sort-by-number](recipes-sort-by-number.kav) | recipes | positive | Sort file names by the number inside them, so page10 comes after page2. |
| [recipes-group-mails-by-order](recipes-group-mails-by-order.kav) | recipes | positive | Group support emails by the order number in their subject, counting those without one. |
| [recipes-total-meeting-time](recipes-total-meeting-time.kav) | recipes | positive | Add up how long a day's meetings take from durations typed in different ways. |
| n/a | stages | | 14.9 checks no literal while compiling, so a literal and text from outside give the same result at every stage |
