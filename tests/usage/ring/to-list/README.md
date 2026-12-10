# ring.to_list

`r.to_list() -> [T]` gives the ring's items as a new list, oldest first, with no limit ([2.2](../../../../docs/spec/02-types/02-collections.md), [14.2](../../../../docs/spec/14-standard-library/02-built-in-methods.md)).

| Case | Category | Check | About |
|---|---|---|---|
| [basic-oldest-first](basic-oldest-first.kav) | basic | positive | four pushes into a ring of 3 |
| n/a | forms | | it has one form: the method call |
| n/a | layout | | made by the tool from the other cases |
| [inputs.cases.toml](inputs.cases.toml) | inputs | positive, 3 rows | variable, list item, smaller ring |
| [types.matrix.toml](types.matrix.toml) | types | positive, matrix | every built-in value type; empty, one, full, and made from more than it holds |
| [nest-in-a-plus](nest-in-a-plus.kav) | nest | positive | `to_list() + [7, 8, 9]` |
| [chain-then-map-join](chain-then-map-join.kav) | chain | positive | `to_list().map(…).join(…)` |
| n/a | places | | a method call is an expression: nest and recipes show it in lambdas, loops and functions |
| n/a | mix | | the recipes use it with other features |
| [edges.cases.toml](edges.cases.toml) | edges | positive, 7 rows | empty, size 0, one, full, after drops, none items, floats |
| [misuse-ring-as-a-list](misuse-ring-as-a-list.kav) | misuse | negative | a ring given to a list variable |
| n/a | fails | | it never fails while running |
| [recipes-chart-recent-temperatures](recipes-chart-recent-temperatures.kav) | recipes | positive | recent temperatures as bars |
| [recipes-median-of-recent-latencies](recipes-median-of-recent-latencies.kav) | recipes | positive | median and slowest of the recent times |
| [recipes-breadcrumbs-of-visited-pages](recipes-breadcrumbs-of-visited-pages.kav) | recipes | positive | breadcrumbs of the last pages |
| n/a | stages | | nothing in it is checked while compiling: it never fails, so a known ring and one worked out while running give the same |
| [conformance: ring-is-not-a-list](../../../conformance/02-types/ring-is-not-a-list.kav) | misuse | negative | a ring given to a function that takes a list |
| [conformance: ring-empty-and-out-of-range-give-none](../../../conformance/14-standard-library/ring-empty-and-out-of-range-give-none.kav) | edges | positive | to_list of an empty ring |
| [conformance: a-ring-pushed-many-times-keeps-its-order](../../../conformance/02-types/a-ring-pushed-many-times-keeps-its-order.kav) | chain | positive | `to_list()[1:3]` |
