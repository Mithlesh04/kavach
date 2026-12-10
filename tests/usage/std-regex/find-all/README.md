# std.regex.Regex.find_all

`r.find_all(text: String) -> [String]`: every match that doesn't overlap the one before. Spec [14.8](../../../../docs/spec/14-standard-library/08-regex.md).

Conformance: [regex-methods](../../../conformance/14-standard-library/regex-methods.kav).

| Case | Category | Check | About |
|---|---|---|---|
| [basic-every-number](basic-every-number.kav) | basic | positive | find_all gives every match, in order. |
| [forms-named-argument.cases.toml](../forms-named-argument.cases.toml) | forms | positive, 1 row | the first argument passed by position and by name: row `find-all` |
| n/a | layout | | made by the tool from the other cases (format.md); no line break changes what the call means |
| [inputs-parameter](inputs-parameter.kav) | inputs | positive | find_all reads text given to a function. |
| n/a | types | | takes `String`s and gives one fixed type (14.8); it has no type parameter |
| [nest-in-a-template](nest-in-a-template.kav) | nest | positive | find_all's count is filled into a template. |
| [chain-map-sum](chain-map-sum.kav) | chain | positive | The matches find_all gives are read as numbers and added. |
| [places-in-a-for-loop.cases.toml](../places-in-a-for-loop.cases.toml) | places | positive, 1 row | called on each line inside a `for` loop: row `find-all` |
| [mix-in-a-record.cases.toml](../mix-in-a-record.cases.toml) | mix | positive, 1 row | a record's field holds the result, and prints inside the record: row `find-all` |
| [mix-lists-tasks-and-generics.cases.toml](mix-lists-tasks-and-generics.cases.toml) | mix | positive, 6 rows | a generic largest, spawned tasks, a dict per line, match on the count, flat_map and sum, a tuple taken apart |
| [edges.cases.toml](edges.cases.toml) | edges | positive, 3 rows | one row per case; each row says what it shows |
| [misuse-no-text](misuse-no-text.kav) | misuse | negative | find_all needs the text to search. |
| n/a | fails | | can't fail: a `Regex` from `regex.new` matches any text in linear time (14.8); an advanced pattern that gives up is under `std.regex.advanced` |
| [recipes-count-words](recipes-count-words.kav) | recipes | positive | Count each word of a text, ignoring case. |
| [recipes-count-hashtags](recipes-count-hashtags.kav) | recipes | positive | Count the hashtags used across posts, ignoring case. |
| [recipes-link-domains](recipes-link-domains.kav) | recipes | positive | List the domains a chat message links to, each once. |
| n/a | stages | | a bad pattern written in quotes is refused while compiling, at `regex.new` or `regex.advanced` (14.8); the method checks nothing more while compiling |
