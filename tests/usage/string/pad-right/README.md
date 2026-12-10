# string.pad_right

`s.pad_right(width: Int, fill: Char = ' ') -> String`: `s` with `fill` added after it until it is `width` characters long. Spec [14.2](../../../../docs/spec/14-standard-library/02-built-in-methods.md).

Conformance: [text-pad-width-over-a-million-panics](../../../conformance/14-standard-library/text-pad-width-over-a-million-panics.kav).

| Case | Category | Check | About |
|---|---|---|---|
| [basic-dots](basic-dots.kav) | basic | positive | pad_right adds a fill after text until it is that wide. |
| n/a | forms | | The named `fill:` is in misuse-wrong-argument-name's fix; there is no other form |
| n/a | layout | | Made by the tool from the other cases; no line break changes what it means |
| [inputs-width-from-data](inputs-width-from-data.kav) | inputs | positive | pad_right takes its width from the longest name, worked out at run time. |
| n/a | types | | It takes and gives fixed types, with no generics |
| [nest-in-a-join](nest-in-a-join.kav) | nest | positive | pad_right is joined with + inside a print. |
| [chain-after-capitalize](chain-after-capitalize.kav) | chain | positive | pad_right works on what capitalize gives. |
| n/a | places | | It works the same wherever it is written; the recipes case puts it in a function |
| [mix-columns.cases.toml](mix-columns.cases.toml) | mix | positive, 8 rows | in a loop over lines, a match arm, a record's method, a dict with if let, a closure, a generic bound, named defaults, fail and catch |
| [edges.cases.toml](edges.cases.toml) | edges | positive, 3 rows | one row per case; each row says what it shows |
| [misuse-wrong-argument-name](misuse-wrong-argument-name.kav) | misuse | negative | pad_right's fill is named fill, not char. |
| n/a | fails | | A width over 1,000,000 panics: already a conformance test, linked above |
| [recipes-dotted-settings](recipes-dotted-settings.kav) | recipes | positive | Print settings as two columns, the names padded with dots. |
| [recipes-fixed-width-export](recipes-fixed-width-export.kav) | recipes | positive | Export people as fixed-width lines for an old system: each field cut or padded to its width. |
| [recipes-task-checklist](recipes-task-checklist.kav) | recipes | positive | Print a checklist of tasks with their state lined up in a column. |
| n/a | stages | | The spec gives no check while compiling for it: a call on literals runs as one on values worked out (14.2) |
