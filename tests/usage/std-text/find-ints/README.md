# std.text.find_ints

`text.find_ints(s: String) -> [Int]`: every whole number written inside `s`, in order; one too big for `Int` is left out. Spec [14.9](../../../../docs/spec/14-standard-library/09-text-and-collections.md).

Conformance: [text-finds-numbers](../../../conformance/14-standard-library/text-finds-numbers.kav), [text-finds-numbers-after-any-letter](../../../conformance/14-standard-library/text-finds-numbers-after-any-letter.kav), [text-finds-the-smallest-int](../../../conformance/14-standard-library/text-finds-the-smallest-int.kav).

| Case | Category | Check | About |
|---|---|---|---|
| [basic-two-numbers](basic-two-numbers.kav) | basic | positive | find_ints gives every whole number written inside text, in order. |
| [forms-named-argument.cases.toml](../forms-named-argument.cases.toml) | forms | positive, 1 row | the text passed by position and by name, as `s:`: row `find_ints` |
| n/a | layout | | made by the tool from the other cases (format.md); no line break changes what the call means |
| [inputs-parameter](inputs-parameter.kav) | inputs | positive | find_ints reads a parameter. |
| n/a | types | | takes one `String` and gives one fixed type (14.9); it has no type parameter |
| [nest-in-a-template](nest-in-a-template.kav) | nest | positive | find_ints is counted inside a template. |
| [chain-then-sum](chain-then-sum.kav) | chain | positive | The numbers find_ints gives are added with sum. |
| [places-in-a-for-loop.cases.toml](../places-in-a-for-loop.cases.toml) | places | positive, 1 row | called on each line inside a `for` loop: row `find_ints` |
| [mix-in-a-record.cases.toml](../mix-in-a-record.cases.toml) | mix | positive, 1 row | a record's field holds the result, and prints inside the record: row `find_ints` |
| [mix-lists-in-loops-dicts-and-generics.cases.toml](mix-lists-in-loops-dicts-and-generics.cases.toml) | mix | positive, 5 rows | sum over lines, match on the count, map_values of a dict, flat_map with all and any, a generic largest |
| [edges.cases.toml](edges.cases.toml) | edges | positive, 6 rows | one row per case; each row says what it shows |
| [misuse-list-argument](misuse-list-argument.kav) | misuse | negative | find_ints reads one text, not a list of them. |
| n/a | fails | | can't fail: it gives a value, or `none`, for any text (14.9) |
| [recipes-compare-versions](recipes-compare-versions.kav) | recipes | positive | Compare two version numbers by their parts, where comparing the text would be wrong. |
| [recipes-days-in-a-booking](recipes-days-in-a-booking.kav) | recipes | positive | Count the days of a booking written as a date range, when it stays in one month. |
| [recipes-score-sheet](recipes-score-sheet.kav) | recipes | positive | Total each player's scores from a typed score sheet, a minus sign counting as negative. |
| n/a | stages | | 14.9 checks no literal while compiling, so a literal and text from outside give the same result at every stage |
