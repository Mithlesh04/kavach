# string.repeat

`s.repeat(n: Int) -> String`: `s` written `n` times; a negative `n` counts as 0. Spec [14.2](../../../../docs/spec/14-standard-library/02-built-in-methods.md).

Conformance: [negative-counts-count-as-zero](../../../conformance/14-standard-library/negative-counts-count-as-zero.kav). Not written: text past 1 GB, a `MemoryError`, as the case would need that much memory.

| Case | Category | Check | About |
|---|---|---|---|
| [basic-three-times](basic-three-times.kav) | basic | positive | repeat gives the text that many times. |
| n/a | forms | | One way to write it: a method call |
| n/a | layout | | Made by the tool from the other cases; no line break changes what it means |
| [inputs-count-from-len](inputs-count-from-len.kav) | inputs | positive | repeat takes its count from another text's length, to underline a title. |
| n/a | types | | It takes and gives fixed types, with no generics |
| [nest-in-a-join](nest-in-a-join.kav) | nest | positive | repeat is used on both sides of a heading joined with +. |
| [chain-then-upper](chain-then-upper.kav) | chain | positive | upper works on what repeat gives. |
| n/a | places | | It works the same wherever it is written; the recipes case puts it in a function |
| [mix-drawing.cases.toml](mix-drawing.cases.toml) | mix | positive, 7 rows | in a for loop over a range, tuples in a template, match arms, map and sum, dict get with ??, a record's method, a spawned task |
| [edges.cases.toml](edges.cases.toml) | edges | positive, 6 rows | one row per case; each row says what it shows |
| [misuse-text-count](misuse-text-count.kav) | misuse | negative | repeat takes an Int count, not text. |
| n/a | fails | | Text past 1 GB is a `MemoryError`; not written, as the case would need that much memory |
| [recipes-bar-chart](recipes-bar-chart.kav) | recipes | positive | Draw a bar chart of sales, one # for each sale. |
| [recipes-boxed-titles](recipes-boxed-titles.kav) | recipes | positive | Draw a box of dashes around each section title of a report. |
| [recipes-indented-categories](recipes-indented-categories.kav) | recipes | positive | Print a shop's categories as an outline, each indented two spaces per level. |
| n/a | stages | | The spec gives no check while compiling for it: a call on literals runs as one on values worked out (14.2) |
