# std.regex.Regex.replace

`r.replace(text: String, with: String) -> String`: `text` with the first match replaced; `$1` and `${name}` in `with` put a group back. Spec [14.8](../../../../docs/spec/14-standard-library/08-regex.md).

Conformance: [regex-replace-changes-only-the-first-match](../../../conformance/14-standard-library/regex-replace-changes-only-the-first-match.kav).

| Case | Category | Check | About |
|---|---|---|---|
| [basic-first-match](basic-first-match.kav) | basic | positive | replace changes only the first match. |
| n/a | forms | | its second parameter is named `with`, a keyword (1.6), so it can't be passed by name, and a positional argument can't follow a named one (3.2) (open question) |
| n/a | layout | | made by the tool from the other cases (format.md); no line break changes what the call means |
| [inputs-parameters](inputs-parameters.kav) | inputs | positive | replace takes the text and what to put from parameters; `$1` and `$2` put the groups back. |
| n/a | types | | takes `String`s and gives one fixed type (14.8); it has no type parameter |
| [nest-in-a-template](nest-in-a-template.kav) | nest | positive | replace is called inside a template. |
| [chain-then-upper](chain-then-upper.kav) | chain | positive | upper works on what replace gives. |
| [places-in-a-for-loop.cases.toml](../places-in-a-for-loop.cases.toml) | places | positive, 1 row | called on each line inside a `for` loop: row `replace` |
| [mix-in-a-record.cases.toml](../mix-in-a-record.cases.toml) | mix | positive, 1 row | a record's field holds the result, and prints inside the record: row `replace` |
| [edges.cases.toml](edges.cases.toml) | edges | positive, 3 rows | one row per case; each row says what it shows |
| [misuse-missing-with](misuse-missing-with.kav) | misuse | negative | replace takes the text and what to put: one argument is not enough. |
| n/a | fails | | can't fail: a `Regex` from `regex.new` matches any text in linear time (14.8); an advanced pattern that gives up is under `std.regex.advanced` |
| [recipes-mask-an-email](recipes-mask-an-email.kav) | recipes | positive | Hide an email's user name but its first letter; `${first}` puts the named group back. |
| n/a | stages | | 14.8 doesn't say a literal pattern is checked while compiling, so a bad literal pattern and one from outside both fail as a `RegexError` value (open question) |
