# std.regex.Regex.replace

`r.replace(text: String, new: String) -> String`: `text` with the first match replaced by `new`; `$1` and `${name}` in `new` put a group back, and `$$` puts a `$`. Spec [14.8](../../../../docs/spec/14-standard-library/08-regex.md).

Conformance: [regex-replace-changes-only-the-first-match](../../../conformance/14-standard-library/regex-replace-changes-only-the-first-match.kav).

| Case | Category | Check | About |
|---|---|---|---|
| [basic-first-match](basic-first-match.kav) | basic | positive | replace changes only the first match. |
| [forms-new-by-name](forms-new-by-name.kav) | forms | positive | the new text by its name, `new` |
| n/a | layout | | made by the tool from the other cases (format.md); no line break changes what the call means |
| [inputs-parameters](inputs-parameters.kav) | inputs | positive | replace takes the text and what to put from parameters; `$1` and `$2` put the groups back. |
| n/a | types | | takes `String`s and gives one fixed type (14.8); it has no type parameter |
| [nest-in-a-template](nest-in-a-template.kav) | nest | positive | replace is called inside a template. |
| [chain-then-upper](chain-then-upper.kav) | chain | positive | upper works on what replace gives. |
| [places-in-a-for-loop.cases.toml](../places-in-a-for-loop.cases.toml) | places | positive, 1 row | called on each line inside a `for` loop: row `replace` |
| [mix-in-a-record.cases.toml](../mix-in-a-record.cases.toml) | mix | positive, 1 row | a record's field holds the result, and prints inside the record: row `replace` |
| [mix-loops-matches-and-defaults.cases.toml](mix-loops-matches-and-defaults.cases.toml) | mix | positive, 6 rows | a template over lines, groups swapped in map, rules from a dict, a while loop, a default argument, match arms on text |
| [edges.cases.toml](edges.cases.toml) | edges | positive, 3 rows | one row per case; each row says what it shows |
| [misuse-missing-with](misuse-missing-with.kav) | misuse | negative | replace takes the text and what to put: one argument is not enough. |
| n/a | fails | | can't fail: a `Regex` from `regex.new` matches any text in linear time (14.8); an advanced pattern that gives up is under `std.regex.advanced` |
| [recipes-mask-an-email](recipes-mask-an-email.kav) | recipes | positive | Hide an email's user name but its first letter; `${first}` puts the named group back. |
| [recipes-one-country-prefix](recipes-one-country-prefix.kav) | recipes | positive | Write Indian phone numbers with one +91 prefix, whatever prefix they were typed with. |
| [recipes-first-name-first](recipes-first-name-first.kav) | recipes | positive | Turn a list of names written last name first into first name first, then sort it. |
| n/a | stages | | a bad pattern written in quotes is refused while compiling, at `regex.new` or `regex.advanced` (14.8); the method checks nothing more while compiling |
