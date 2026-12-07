# std.regex.Regex.replace_all

`r.replace_all(text: String, with: String) -> String`: `text` with every match replaced. Spec [14.8](../../../../docs/spec/14-standard-library/08-regex.md).

Conformance: [regex-replace-changes-only-the-first-match](../../../conformance/14-standard-library/regex-replace-changes-only-the-first-match.kav).

| Case | Category | Check | About |
|---|---|---|---|
| [basic-every-match](basic-every-match.kav) | basic | positive | replace_all changes every match. |
| n/a | forms | | its second parameter is named `with`, a keyword (1.6), so it can't be passed by name, and a positional argument can't follow a named one (3.2) (open question) |
| n/a | layout | | made by the tool from the other cases (format.md); no line break changes what the call means |
| [inputs-named-groups](inputs-named-groups.kav) | inputs | positive | replace_all puts named groups back with `${name}`, written in quotes so nothing is filled in. |
| n/a | types | | takes `String`s and gives one fixed type (14.8); it has no type parameter |
| [nest-in-a-comparison](nest-in-a-comparison.kav) | nest | positive | replace_all's result is measured inside a comparison. |
| [chain-then-trim](chain-then-trim.kav) | chain | positive | trim works on what replace_all gives. |
| [places-in-a-for-loop.cases.toml](../places-in-a-for-loop.cases.toml) | places | positive, 1 row | called on each line inside a `for` loop: row `replace-all` |
| [mix-in-a-record.cases.toml](../mix-in-a-record.cases.toml) | mix | positive, 1 row | a record's field holds the result, and prints inside the record: row `replace-all` |
| [edges.cases.toml](edges.cases.toml) | edges | positive, 4 rows | one row per case; each row says what it shows |
| [misuse-on-text](misuse-on-text.kav) | misuse | negative | Text has no replace_all: a String's replace already changes every match. |
| n/a | fails | | can't fail: a `Regex` from `regex.new` matches any text in linear time (14.8); an advanced pattern that gives up is under `std.regex.advanced` |
| [recipes-mask-a-card](recipes-mask-a-card.kav) | recipes | positive | Hide every digit of a card number but the last four. |
| n/a | stages | | 14.8 doesn't say a literal pattern is checked while compiling, so a bad literal pattern and one from outside both fail as a `RegexError` value (open question) |
