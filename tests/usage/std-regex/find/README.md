# std.regex.Regex.find

`r.find(text: String) -> String?`: the first match, or `none`. Spec [14.8](../../../../docs/spec/14-standard-library/08-regex.md).

Conformance: [regex-methods](../../../conformance/14-standard-library/regex-methods.kav).

| Case | Category | Check | About |
|---|---|---|---|
| [basic-first-match](basic-first-match.kav) | basic | positive | find gives the first match, or none. |
| [forms-named-argument.cases.toml](../forms-named-argument.cases.toml) | forms | positive, 1 row | the first argument passed by position and by name: row `find` |
| n/a | layout | | made by the tool from the other cases (format.md); no line break changes what the call means |
| [inputs-parameter](inputs-parameter.kav) | inputs | positive | find reads a line given to a function, with a default for no match. |
| n/a | types | | takes `String`s and gives one fixed type (14.8); it has no type parameter |
| [nest-in-a-conversion](nest-in-a-conversion.kav) | nest | positive | find's match is read as a number inside arithmetic. |
| [chain-then-len](chain-then-len.kav) | chain | positive | len works on find's match. |
| [places-in-a-for-loop.cases.toml](../places-in-a-for-loop.cases.toml) | places | positive, 1 row | called on each line inside a `for` loop: row `find` |
| [mix-in-a-record.cases.toml](../mix-in-a-record.cases.toml) | mix | positive, 1 row | a record's field holds the result, and prints inside the record: row `find` |
| [mix-optionals-in-loops-and-records.cases.toml](mix-optionals-in-loops-and-records.cases.toml) | mix | positive, 6 rows | if let over lines, match arms with a guard, a key for a dict, a lambda in map, an optional record field, a function that fails without a match |
| [edges.cases.toml](edges.cases.toml) | edges | positive, 4 rows | one row per case; each row says what it shows |
| [misuse-optional-as-string](misuse-optional-as-string.kav) | misuse | negative | find gives a String?, so it needs a default where a String is wanted. |
| n/a | fails | | can't fail: a `Regex` from `regex.new` matches any text in linear time (14.8); an advanced pattern that gives up is under `std.regex.advanced` |
| [recipes-first-email](recipes-first-email.kav) | recipes | positive | Find the first email address in a message. |
| [recipes-invoice-in-a-mail](recipes-invoice-in-a-mail.kav) | recipes | positive | Find the first invoice number each customer's mail mentions. |
| [recipes-check-a-tool-version](recipes-check-a-tool-version.kav) | recipes | positive | Read the version a tool prints and check it is at least 1.4.0, comparing the parts as numbers. |
| n/a | stages | | a bad pattern written in quotes is refused while compiling, at `regex.new` or `regex.advanced` (14.8); the method checks nothing more while compiling |
