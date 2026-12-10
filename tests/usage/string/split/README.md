# string.split

`s.split(sep: String) -> [String]`: the parts of `s` between each `sep`, empty parts included; `sep` may be a `Char`. Empty text is one empty part, `[""]`. An empty `sep` panics. Spec [14.2](../../../../docs/spec/14-standard-library/02-built-in-methods.md).

Conformance: [text-split](../../../conformance/14-standard-library/text-split.kav), [split-on-empty-text-panics](../../../conformance/14-standard-library/split-on-empty-text-panics.kav).

| Case | Category | Check | About |
|---|---|---|---|
| [basic-comma](basic-comma.kav) | basic | positive | split gives the parts between each separator. |
| n/a | forms | | One way to write it: a method call |
| n/a | layout | | Made by the tool from the other cases; no line break changes what it means |
| [inputs-parameter](inputs-parameter.kav) | inputs | positive | split takes its separator from a parameter, one or several characters long. |
| [types-char-separator](types-char-separator.kav) | types | positive | split takes a Char as its separator, as contains takes a Char. |
| [nest-in-a-map](nest-in-a-map.kav) | nest | positive | split is called inside map's lambda, giving a list of lists. |
| [chain-map-sum](chain-map-sum.kav) | chain | positive | The parts from split are read as numbers and added up. |
| [chain-then-index](chain-then-index.kav) | chain | positive | An index on split's result picks one part. |
| [places-in-a-for-loop](places-in-a-for-loop.kav) | places | positive | split runs in the header of a for loop. |
| [mix-fields.cases.toml](mix-fields.cases.toml) | mix | positive, 8 rows | into records in a loop over lines, a match on the count, dict counts, find with ?., all and any, union variants, a generic bound, spawned tasks |
| [edges.cases.toml](edges.cases.toml) | edges | positive, 6 rows | one row per case; each row says what it shows |
| [misuse-no-separator](misuse-no-separator.kav) | misuse | negative | split needs a separator; words splits at white space. |
| [fails-separator-worked-out-empty](fails-separator-worked-out-empty.kav) | fails | failure | A separator worked out to empty text panics when split runs. |
| [recipes-read-a-csv-line](recipes-read-a-csv-line.kav) | recipes | positive | Read one CSV line of an order into its fields. |
| [recipes-read-a-query-string](recipes-read-a-query-string.kav) | recipes | positive | Read a URL's query string into a dict; a key with no `=` is a flag set to true. |
| [recipes-total-a-csv-column](recipes-total-a-csv-column.kav) | recipes | positive | Total a CSV file's amounts per category, counting rows whose amount isn't a number. |
| n/a | stages | | The spec gives no check while compiling for it: a call on literals runs as one on values worked out (14.2) |
