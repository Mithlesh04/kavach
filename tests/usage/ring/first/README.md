# ring.first

`r.first() -> T?` is the oldest item the ring holds, or `none` when it is empty ([2.2](../../../../docs/spec/02-types/02-collections.md)).

| Case | Category | Check | About |
|---|---|---|---|
| [basic-oldest-item](basic-oldest-item.kav) | basic | positive | the oldest after a drop |
| n/a | forms | | it has one form: the method call |
| n/a | layout | | made by the tool from the other cases |
| [inputs.cases.toml](inputs.cases.toml) | inputs | positive, 4 rows | variable, list item, smaller ring, empty ring |
| [types.matrix.toml](types.matrix.toml) | types | positive, matrix | every built-in value type; empty, one, full, and made from more than it holds |
| [nest-in-arithmetic](nest-in-arithmetic.kav) | nest | positive | `last() ?? 0` minus `first() ?? 0` |
| [chain-then-upper](chain-then-upper.kav) | chain | positive | `first()?.upper()` |
| n/a | places | | a method call is an expression: nest and recipes show it in lambdas, loops and functions |
| n/a | mix | | the recipes use it with other features |
| [edges.cases.toml](edges.cases.toml) | edges | positive, 7 rows | empty, one, after a drop, size 0, Unicode, largest UInt64, a list |
| [misuse-optional-in-arithmetic](misuse-optional-in-arithmetic.kav) | misuse | negative | `first() + 1` without `??` |
| n/a | fails | | it never fails while running |
| [recipes-change-over-the-window](recipes-change-over-the-window.kav) | recipes | positive | each price against the oldest of the window |
| [recipes-oldest-alert-kept](recipes-oldest-alert-kept.kav) | recipes | positive | the oldest alert still kept |
| [recipes-speed-over-a-window](recipes-speed-over-a-window.kav) | recipes | positive | speed from the oldest and newest positions |
| [stages-unwrap-of-empty](stages-unwrap-of-empty.kav) | stages | failure | `first().unwrap()` on an empty ring panics while running |
| [conformance: ring-empty-and-out-of-range-give-none](../../../conformance/14-standard-library/ring-empty-and-out-of-range-give-none.kav) | edges | positive | first of an empty ring |
| [conformance: a-ring-pushed-many-times-keeps-its-order](../../../conformance/02-types/a-ring-pushed-many-times-keeps-its-order.kav) | edges | positive | first after a hundred pushes |
