# std.regex.Regex.named_captures

`r.named_captures(text: String) -> {String: String}?`: for the first match, each named group that took part, by name; `none` without a match. Spec [14.8](../../../../docs/spec/14-standard-library/08-regex.md).

Conformance: [regex-captures-mark-groups-that-did-not-take-part](../../../conformance/14-standard-library/regex-captures-mark-groups-that-did-not-take-part.kav).

| Case | Category | Check | About |
|---|---|---|---|
| [basic-two-names](basic-two-names.kav) | basic | positive | named_captures gives each named group that took part, by name. |
| [forms-named-argument.cases.toml](../forms-named-argument.cases.toml) | forms | positive, 1 row | the first argument passed by position and by name: row `named-captures` |
| n/a | layout | | made by the tool from the other cases (format.md); no line break changes what the call means |
| [inputs-parameter](inputs-parameter.kav) | inputs | positive | named_captures reads a line given to a function. |
| n/a | types | | takes `String`s and gives one fixed type (14.8); it has no type parameter |
| [nest-in-arithmetic](nest-in-arithmetic.kav) | nest | positive | A named group is read as a number inside arithmetic. |
| [chain-then-len](chain-then-len.kav) | chain | positive | The dict named_captures gives is counted. |
| [places-in-a-for-loop.cases.toml](../places-in-a-for-loop.cases.toml) | places | positive, 1 row | called on each line inside a `for` loop: row `named-captures` |
| [mix-in-a-record.cases.toml](../mix-in-a-record.cases.toml) | mix | positive, 1 row | a record's field holds the result, and prints inside the record: row `named-captures` |
| [mix-dict-reads-in-loops-and-records.cases.toml](mix-dict-reads-in-loops-and-records.cases.toml) | mix | positive, 5 rows | ?. over lines, match arms with a guard on a key, a record made from the groups, map and filter, a module constant pattern |
| [edges.cases.toml](edges.cases.toml) | edges | positive, 2 rows | one row per case; each row says what it shows |
| [misuse-key-without-default](misuse-key-without-default.kav) | misuse | negative | Reading a key from the dict gives a String?, so it needs a default. |
| n/a | fails | | can't fail: a `Regex` from `regex.new` matches any text in linear time (14.8); an advanced pattern that gives up is under `std.regex.advanced` |
| [recipes-read-log-lines](recipes-read-log-lines.kav) | recipes | positive | Read the level and message of each log line with named groups. |
| [recipes-commits-per-author](recipes-commits-per-author.kav) | recipes | positive | Count the commits of a short git log by author, read from a named group. |
| [recipes-read-money-amounts](recipes-read-money-amounts.kav) | recipes | positive | Read money amounts into whole cents, where the cents part may be left out. |
| n/a | stages | | a bad pattern written in quotes is refused while compiling, at `regex.new` or `regex.advanced` (14.8); the method checks nothing more while compiling |
