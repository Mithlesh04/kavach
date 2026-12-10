# std.regex.Regex.split

`r.split(text: String) -> [String]`: the parts of `text` between matches; empty text is one empty part, `[""]`. Spec [14.8](../../../../docs/spec/14-standard-library/08-regex.md).

Conformance: [regex-methods](../../../conformance/14-standard-library/regex-methods.kav).

| Case | Category | Check | About |
|---|---|---|---|
| [basic-two-separators](basic-two-separators.kav) | basic | positive | split gives the parts of the text between matches. |
| [forms-named-argument.cases.toml](../forms-named-argument.cases.toml) | forms | positive, 1 row | the first argument passed by position and by name: row `split` |
| n/a | layout | | made by the tool from the other cases (format.md); no line break changes what the call means |
| [inputs-parameter](inputs-parameter.kav) | inputs | positive | split reads a line given to a function. |
| n/a | types | | takes `String`s and gives one fixed type (14.8); it has no type parameter |
| [nest-in-a-template](nest-in-a-template.kav) | nest | positive | split's parts are counted inside a template. |
| [chain-then-map](chain-then-map.kav) | chain | positive | The parts split gives are put in capitals with map. |
| [places-in-a-for-loop.cases.toml](../places-in-a-for-loop.cases.toml) | places | positive, 1 row | called on each line inside a `for` loop: row `split` |
| [mix-in-a-record.cases.toml](../mix-in-a-record.cases.toml) | mix | positive, 1 row | a record's field holds the result, and prints inside the record: row `split` |
| [mix-loops-matches-and-tasks.cases.toml](mix-loops-matches-and-tasks.cases.toml) | mix | positive, 5 rows | a dict filled over lines, match on the count with a guard, map and sum, if let with get, a spawned task |
| [edges.cases.toml](edges.cases.toml) | edges | positive, 4 rows | one row per case; each row says what it shows |
| [misuse-no-text](misuse-no-text.kav) | misuse | negative | split takes the text to cut. |
| n/a | fails | | can't fail: a `Regex` from `regex.new` matches any text in linear time (14.8); an advanced pattern that gives up is under `std.regex.advanced` |
| [recipes-read-settings](recipes-read-settings.kav) | recipes | positive | Read the settings of a line whose pairs are separated by ; or , with any spaces. |
| [recipes-label-from-a-field-name](recipes-label-from-a-field-name.kav) | recipes | positive | Make a readable label from a field name joined with underscores, dashes or spaces. |
| [recipes-words-per-sentence](recipes-words-per-sentence.kav) | recipes | positive | Split a paragraph into sentences at . ! or ? and count the words of each. |
| n/a | stages | | a bad pattern written in quotes is refused while compiling, at `regex.new` or `regex.advanced` (14.8); the method checks nothing more while compiling |
