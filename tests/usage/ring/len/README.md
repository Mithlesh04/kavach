# ring.len

`r.len() -> Int` is how many items the ring holds: from 0 up to its size, never more ([2.2](../../../../docs/spec/02-types/02-collections.md), [14.2](../../../../docs/spec/14-standard-library/02-built-in-methods.md)).

| Case | Category | Check | About |
|---|---|---|---|
| [basic-count-after-pushes](basic-count-after-pushes.kav) | basic | positive | five pushes into a ring of 3 |
| n/a | forms | | it has one form: the method call |
| n/a | layout | | made by the tool from the other cases |
| [inputs.cases.toml](inputs.cases.toml) | inputs | positive, 4 rows | variable, parentheses, list item, a ring made from it |
| [types.matrix.toml](types.matrix.toml) | types | positive, matrix | every built-in value type; empty, one, full, and made from more than it holds |
| [nest-as-an-index](nest-as-an-index.kav) | nest | positive | `names[recent.len()]` |
| [chain-then-is-even](chain-then-is-even.kav) | chain | positive | `len().is_even()` |
| n/a | places | | a method call is an expression: nest and recipes show it in lambdas, loops and functions |
| n/a | mix | | the recipes use it with other features |
| [edges.cases.toml](edges.cases.toml) | edges | positive, 6 rows | empty, max 0, one, full, size 1000 |
| [misuse-len-as-a-function](misuse-len-as-a-function.kav) | misuse | negative | `len(recent)` |
| n/a | fails | | it never fails while running |
| [recipes-show-n-of-the-last-messages](recipes-show-n-of-the-last-messages.kav) | recipes | positive | how many recent messages are held |
| [recipes-average-of-the-last-readings](recipes-average-of-the-last-readings.kav) | recipes | positive | an average over the ring's length |
| [recipes-progress-of-a-buffer](recipes-progress-of-a-buffer.kav) | recipes | positive | how full a buffer is |
| [stages-index-by-len](stages-index-by-len.kav) | stages | failure | `names[recent.len()]` past the end panics while running |
| [conformance: ring-keeps-the-last-n](../../../conformance/02-types/ring-keeps-the-last-n.kav) | edges | positive | len of a ring made with `Ring.capacity(0)` |
| [conformance: ring-empty-and-out-of-range-give-none](../../../conformance/14-standard-library/ring-empty-and-out-of-range-give-none.kav) | edges | positive | len after one push |
