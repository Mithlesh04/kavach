# string.starts_with

`s.starts_with(part: String) -> Bool`: whether `s` begins with `part`, a `String` or a `Char`. An empty `part` is at the start of every text. Spec [14.2](../../../../docs/spec/14-standard-library/02-built-in-methods.md).

| Case | Category | Check | About |
|---|---|---|---|
| [basic-url-scheme](basic-url-scheme.kav) | basic | positive | starts_with tells whether text begins with a part. |
| n/a | forms | | One way to write it: a method call |
| n/a | layout | | Made by the tool from the other cases; no line break changes what it means |
| [inputs-variable-and-call](inputs-variable-and-call.kav) | inputs | positive | starts_with takes its part from a variable and from a function. |
| [types-char-part](types-char-part.kav) | types | positive | starts_with takes a Char, as contains does, to check a line's first character. |
| [nest-in-a-filter](nest-in-a-filter.kav) | nest | positive | starts_with is the test inside a filter. |
| [chain-after-lower](chain-after-lower.kav) | chain | positive | starts_with after lower checks a prefix whatever its case. |
| n/a | places | | It works the same wherever it is written; the recipes case puts it in a function |
| [mix-routing.cases.toml](mix-routing.cases.toml) | mix | positive, 7 rows | as match guards, find over dict keys, all and count in a template, a record, ?. on the first line, a while loop, example lines |
| [edges.cases.toml](edges.cases.toml) | edges | positive, 7 rows | one row per case; each row says what it shows |
| [misuse-number-part](misuse-number-part.kav) | misuse | negative | starts_with takes text, not a number. |
| n/a | fails | | It never fails: every text gives a result (14.2) |
| [recipes-skip-comments](recipes-skip-comments.kav) | recipes | positive | Read a config, skipping its comment lines. |
| [recipes-route-requests](recipes-route-requests.kav) | recipes | positive | Route each HTTP request line to an answer by the start of its path and its method. |
| [recipes-count-by-code-prefix](recipes-count-by-code-prefix.kav) | recipes | positive | Count a warehouse's products in each department, named by the prefix of their codes. |
| n/a | stages | | The spec gives no check while compiling for it: a call on literals runs as one on values worked out (14.2) |
