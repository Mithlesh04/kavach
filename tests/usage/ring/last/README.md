# ring.last

`r.last() -> T?` is the newest item pushed, or `none` when the ring is empty ([2.2](../../../../docs/spec/02-types/02-collections.md)).

| Case | Category | Check | About |
|---|---|---|---|
| [basic-newest-item](basic-newest-item.kav) | basic | positive | the newest of two pushes |
| n/a | forms | | it has one form: the method call |
| n/a | layout | | made by the tool from the other cases |
| [inputs.cases.toml](inputs.cases.toml) | inputs | positive, 4 rows | variable, list item, larger ring, empty ring |
| [types.matrix.toml](types.matrix.toml) | types | positive, matrix | every built-in value type; empty, one, full, and made from more than it holds |
| [nest-as-a-dict-key](nest-as-a-dict-key.kav) | nest | positive | `ages[seen.last() ?? ""]` |
| [chain-then-len](chain-then-len.kav) | chain | positive | `last()?.len()` on Unicode text |
| n/a | places | | a method call is an expression: nest and recipes show it in lambdas, loops and functions |
| n/a | mix | | the recipes use it with other features |
| [edges.cases.toml](edges.cases.toml) | edges | positive, 6 rows | empty, one, after a drop, size 0, smallest Int, a tuple |
| [misuse-unwrapped-text](misuse-unwrapped-text.kav) | misuse | negative | `last().upper()` on an optional |
| n/a | fails | | it never fails while running |
| [recipes-latest-status](recipes-latest-status.kav) | recipes | positive | the newest status of a job |
| [recipes-temperature-trend](recipes-temperature-trend.kav) | recipes | positive | a trend from the newest and oldest |
| [recipes-repeat-the-last-command](recipes-repeat-the-last-command.kav) | recipes | positive | `!!` runs the last command |
| [stages-unwrap-of-size-zero](stages-unwrap-of-size-zero.kav) | stages | failure | `last().unwrap()` on a ring of size 0 panics while running |
| [conformance: ring-keeps-the-last-n](../../../conformance/02-types/ring-keeps-the-last-n.kav) | basic | positive | last after four pushes |
| [conformance: ring-empty-and-out-of-range-give-none](../../../conformance/14-standard-library/ring-empty-and-out-of-range-give-none.kav) | edges | positive | last of an empty ring |
