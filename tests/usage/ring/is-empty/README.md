# ring.is_empty

`r.is_empty() -> Bool` is `true` when the ring holds no items ([2.2](../../../../docs/spec/02-types/02-collections.md), [14.2](../../../../docs/spec/14-standard-library/02-built-in-methods.md)).

| Case | Category | Check | About |
|---|---|---|---|
| [basic-before-and-after](basic-before-and-after.kav) | basic | positive | a new ring, then after a push |
| n/a | forms | | it has one form: the method call |
| n/a | layout | | made by the tool from the other cases |
| [inputs.cases.toml](inputs.cases.toml) | inputs | positive, 4 rows | variable, list item, rings made from its items |
| [types.matrix.toml](types.matrix.toml) | types | positive, matrix | every built-in value type; empty, one, full, and made from more than it holds |
| [nest-in-a-condition](nest-in-a-condition.kav) | nest | positive | `if not recent.is_empty()` |
| n/a | chain | | it gives a `Bool`, which has no methods to chain here |
| n/a | places | | a method call is an expression: nest and recipes show it in lambdas, loops and functions |
| n/a | mix | | the recipes use it with other features |
| [edges.cases.toml](edges.cases.toml) | edges | positive, 5 rows | no items, size 0, items that are none, "" or [] |
| [misuse-given-an-argument](misuse-given-an-argument.kav) | misuse | negative | `is_empty(0)` |
| n/a | fails | | it never fails while running |
| [recipes-no-recent-errors](recipes-no-recent-errors.kav) | recipes | positive | healthy with no recent errors |
| [recipes-report-recent-failures](recipes-report-recent-failures.kav) | recipes | positive | all passed, or the recent failures |
| [recipes-status-line-of-events](recipes-status-line-of-events.kav) | recipes | positive | a status line for an empty ring |
| n/a | stages | | nothing in it is checked while compiling: it never fails, so a known ring and one worked out while running give the same |
| [conformance: ring-empty-and-out-of-range-give-none](../../../conformance/14-standard-library/ring-empty-and-out-of-range-give-none.kav) | basic | positive | empty, then one push |
