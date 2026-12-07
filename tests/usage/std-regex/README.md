# std-regex

The `std.regex` module ([14.8](../../../docs/spec/14-standard-library/08-regex.md)): `regex.new` and `regex.advanced`, and the methods of a `Regex`. Each has a folder. Patterns are written in quotes, which take no escapes (1.7). How a `Regex` prints and compares is in conformance: [regexes-are-equal-when-their-patterns-are](../../conformance/14-standard-library/regexes-are-equal-when-their-patterns-are.kav).

## Items

| Item | Positive | Negative | Failure | Files |
|---|---|---|---|---|
| [std.regex.advanced](advanced/README.md) | 12 | 1 | 1 | 8 |
| [std.regex.Regex.captures](captures/README.md) | 12 | 1 | 0 | 7 |
| [std.regex.Regex.find_all](find-all/README.md) | 11 | 1 | 0 | 7 |
| [std.regex.Regex.find](find/README.md) | 12 | 1 | 0 | 7 |
| [std.regex.Regex.is_match](is-match/README.md) | 13 | 1 | 0 | 7 |
| [std.regex.Regex.named_captures](named-captures/README.md) | 10 | 1 | 0 | 7 |
| [std.regex.new](new/README.md) | 15 | 1 | 1 | 8 |
| [std.regex.Regex.replace_all](replace-all/README.md) | 11 | 1 | 0 | 7 |
| [std.regex.Regex.replace](replace/README.md) | 10 | 1 | 0 | 7 |
| [std.regex.Regex.split](split/README.md) | 11 | 1 | 0 | 7 |

## Tables for several items

Each row covers one item, named in its first column.

| File | Category | Check |
|---|---|---|
| [forms-named-argument.cases.toml](forms-named-argument.cases.toml) | forms | positive, 8 rows |
| [places-in-a-for-loop.cases.toml](places-in-a-for-loop.cases.toml) | places | positive, 10 rows |
| [mix-in-a-record.cases.toml](mix-in-a-record.cases.toml) | mix | positive, 10 rows |
