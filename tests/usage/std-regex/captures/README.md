# std.regex.Regex.captures

`r.captures(text: String) -> [String?]?`: for the first match, the whole match then each group, `none` for a group that didn't take part; `none` without a match. Spec [14.8](../../../../docs/spec/14-standard-library/08-regex.md).

Conformance: [regex-captures-mark-groups-that-did-not-take-part](../../../conformance/14-standard-library/regex-captures-mark-groups-that-did-not-take-part.kav).

| Case | Category | Check | About |
|---|---|---|---|
| [basic-two-groups](basic-two-groups.kav) | basic | positive | captures gives the whole match, then each group. |
| [forms-named-argument.cases.toml](../forms-named-argument.cases.toml) | forms | positive, 1 row | the first argument passed by position and by name: row `captures` |
| n/a | layout | | made by the tool from the other cases (format.md); no line break changes what the call means |
| [inputs-parameter](inputs-parameter.kav) | inputs | positive | captures reads a line given to a function and picks one group. |
| n/a | types | | takes `String`s and gives one fixed type (14.8); it has no type parameter |
| [nest-in-if-let](nest-in-if-let.kav) | nest | positive | captures is the value an if let takes apart. |
| [chain-then-len](chain-then-len.kav) | chain | positive | The groups captures gives are counted. |
| [places-in-a-for-loop.cases.toml](../places-in-a-for-loop.cases.toml) | places | positive, 1 row | called on each line inside a `for` loop: row `captures` |
| [mix-in-a-record.cases.toml](../mix-in-a-record.cases.toml) | mix | positive, 1 row | a record's field holds the result, and prints inside the record: row `captures` |
| [mix-groups-in-matches-records-and-dicts.cases.toml](mix-groups-in-matches-records-and-dicts.cases.toml) | mix | positive, 5 rows | match arms with a guard on a group, a lambda in map, a record with an optional field, a dict filled over lines, count over the groups |
| [edges.cases.toml](edges.cases.toml) | edges | positive, 4 rows | one row per case; each row says what it shows |
| [misuse-groups-as-strings](misuse-groups-as-strings.kav) | misuse | negative | A group may not take part, so captures holds String? items. |
| n/a | fails | | can't fail: a `Regex` from `regex.new` matches any text in linear time (14.8); an advanced pattern that gives up is under `std.regex.advanced` |
| [recipes-next-version](recipes-next-version.kav) | recipes | positive | Read the parts of a version tag and write the next minor version. |
| [recipes-error-entries](recipes-error-entries.kav) | recipes | positive | Read the day, time and message of each error in a log into records. |
| [recipes-settings-with-units](recipes-settings-with-units.kav) | recipes | positive | Read numeric settings whose unit may be left out, turning seconds into milliseconds. |
| n/a | stages | | a bad pattern written in quotes is refused while compiling, at `regex.new` or `regex.advanced` (14.8); the method checks nothing more while compiling |
