# text-builder.to_string

`b.to_string() -> String`: the text of `b`, copied. Spec [2.18](../../../../docs/spec/02-types/18-text-views.md).

Conformance: [text-builders-change-in-place](../../../conformance/02-types/text-builders-change-in-place.kav).

| Case | Category | Check | About |
|---|---|---|---|
| [basic-copy-out](basic-copy-out.kav) | basic | positive | to_string gives the builder's text as a String. |
| n/a | forms | | One way to write it: a method call |
| n/a | layout | | Made by the tool from the other cases; no line break changes what it means |
| n/a | inputs | | It takes nothing but the builder |
| n/a | types | | It takes and gives fixed types (2.18), with no generics |
| n/a | nest | | It is called inside other calls in the recipes case |
| [chain-then-upper](chain-then-upper.kav) | chain | positive | String's methods work on what to_string gives. |
| n/a | places | | It works the same wherever it is written; the recipes case puts it in a function and a loop |
| [mix-records-dicts-and-tasks.cases.toml](mix-records-dicts-and-tasks.cases.toml) | mix | positive, 6 rows | to_string into a record field, a dict key in brackets, a match on text, copies kept in a list, a spawned task, the same as String(b) |
| [edges-copy-kept](edges-copy-kept.kav) | edges | positive | The String to_string gave keeps its text when the builder changes after. |
| [misuse-builder-as-string](misuse-builder-as-string.kav) | misuse | negative | A builder is not a String: to_string copies its text out. |
| n/a | fails | | It never fails (2.18) |
| [recipes-csv-report](recipes-csv-report.kav) | recipes | positive | Build a CSV report line by line and give it back as a String. |
| [recipes-sql-in-list](recipes-sql-in-list.kav) | recipes | positive | Build a SQL query whose IN list holds a list of ids, and give it back as a String. |
| [recipes-cache-rendered-pages](recipes-cache-rendered-pages.kav) | recipes | positive | Render pages once into Strings kept in a dict, then serve requests from it. |
| n/a | stages | | The spec gives no check while compiling for a builder (2.18): it runs the same with literals |
