# std.regex.Regex.is_match

`r.is_match(text: String) -> Bool`: whether the pattern matches anywhere in `text`. Spec [14.8](../../../../docs/spec/14-standard-library/08-regex.md).

Conformance: [regex-methods](../../../conformance/14-standard-library/regex-methods.kav).

| Case | Category | Check | About |
|---|---|---|---|
| [basic-whole-text](basic-whole-text.kav) | basic | positive | is_match tells whether the pattern matches anywhere in the text. |
| [forms-named-argument.cases.toml](../forms-named-argument.cases.toml) | forms | positive, 1 row | the first argument passed by position and by name: row `is-match` |
| n/a | layout | | made by the tool from the other cases (format.md); no line break changes what the call means |
| [inputs-parameters](inputs-parameters.kav) | inputs | positive | is_match takes a Regex and the text from parameters. |
| n/a | types | | takes `String`s and gives one fixed type (14.8); it has no type parameter |
| [nest-in-a-filter](nest-in-a-filter.kav) | nest | positive | is_match is the test inside a filter. |
| [chain-after-trim](chain-after-trim.kav) | chain | positive | is_match checks what trim gives. |
| [places-in-a-for-loop.cases.toml](../places-in-a-for-loop.cases.toml) | places | positive, 1 row | called on each line inside a `for` loop: row `is-match` |
| [mix-in-a-record.cases.toml](../mix-in-a-record.cases.toml) | mix | positive, 1 row | a record's field holds the result, and prints inside the record: row `is-match` |
| [mix-guards-loops-and-dicts.cases.toml](mix-guards-loops-and-dicts.cases.toml) | mix | positive, 5 rows | guards in match arms, count and any over lines, a while condition, a dict's values, optionals in a template |
| [edges.cases.toml](edges.cases.toml) | edges | positive, 5 rows | one row per case; each row says what it shows |
| [misuse-number-text](misuse-number-text.kav) | misuse | negative | is_match takes text, not a number. |
| n/a | fails | | can't fail: a `Regex` from `regex.new` matches any text in linear time (14.8); an advanced pattern that gives up is under `std.regex.advanced` |
| [recipes-serious-log-lines](recipes-serious-log-lines.kav) | recipes | positive | Keep the log lines that are warnings or errors. |
| [recipes-validate-a-form](recipes-validate-a-form.kav) | recipes | positive | Check each field of a sign-up form against its own pattern and list the ones that fail. |
| [recipes-sort-downloads](recipes-sort-downloads.kav) | recipes | positive | Sort downloaded files into folders by the first rule whose pattern matches the name. |
| n/a | stages | | a bad pattern written in quotes is refused while compiling, at `regex.new` or `regex.advanced` (14.8); the method checks nothing more while compiling |
