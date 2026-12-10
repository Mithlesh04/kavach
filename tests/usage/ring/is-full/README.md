# ring.is_full

`r.is_full() -> Bool` is `true` when the ring holds as many items as its size. A push onto a full ring still works: it drops the oldest item ([2.2](../../../../docs/spec/02-types/02-collections.md), [14.2](../../../../docs/spec/14-standard-library/02-built-in-methods.md)).

| Case | Category | Check | About |
|---|---|---|---|
| [basic-full-after-n](basic-full-after-n.kav) | basic | positive | after 1, 2 and 3 pushes into a ring of 2 |
| n/a | forms | | it has one form: the method call |
| n/a | layout | | made by the tool from the other cases |
| [inputs.cases.toml](inputs.cases.toml) | inputs | positive, 3 rows | variable, list item, smaller ring |
| [types.matrix.toml](types.matrix.toml) | types | positive, matrix | every built-in value type; empty, one, full, and made from more than it holds |
| [nest-in-an-if-value](nest-in-an-if-value.kav) | nest | positive | an `if` on it gives the label |
| n/a | chain | | it gives a `Bool`, which has no methods to chain here |
| n/a | places | | a method call is an expression: nest and recipes show it in lambdas, loops and functions |
| n/a | mix | | the recipes use it with other features |
| [edges.cases.toml](edges.cases.toml) | edges | positive, 6 rows | empty, one short, exactly full, given more, size 1, size 500 |
| [misuse-full-as-a-method-name](misuse-full-as-a-method-name.kav) | misuse | negative | `recent.full()` |
| n/a | fails | | it never fails while running |
| [recipes-wait-for-enough-samples](recipes-wait-for-enough-samples.kav) | recipes | positive | an average once there are enough samples |
| [recipes-rate-limit-requests](recipes-rate-limit-requests.kav) | recipes | positive | three requests in ten seconds |
| [recipes-send-a-batch-when-full](recipes-send-a-batch-when-full.kav) | recipes | positive | a batch sent each time the ring fills |
| n/a | stages | | nothing in it is checked while compiling: it never fails, so a known ring and one worked out while running give the same |
| [conformance: ring-keeps-the-last-n](../../../conformance/02-types/ring-keeps-the-last-n.kav) | basic | positive | a ring made by `Ring.capacity` after 4 pushes |
