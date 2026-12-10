# list.unique_by

`items.unique_by(key: fn(T) -> K) -> [T]` gives the first item with each `key(item)`, in order: `sales.unique_by(.region)` is one sale for each region ([14.2](../../../../docs/spec/14-standard-library/02-built-in-methods.md#grouping-and-statistics)).

| Case | Category | Check | About |
|---|---|---|---|
| [basic-first-of-each-length](basic-first-of-each-length.kav) | basic | positive | the first word of each length |
| n/a | forms | | it has one form: the method call |
| n/a | layout | | made by the tool from the other cases |
| [inputs.cases.toml](inputs.cases.toml) | inputs | positive, 4 rows | `.field`, Int, tuple and Bool keys |
| [types.matrix.toml](types.matrix.toml) | types | positive, matrix | every built-in value type but the floats (their `==` warns), empty, one and many items |
| [types-float.matrix.toml](types-float.matrix.toml) | types | warning, matrix | `Float` and `Float32`, whose `==` warns (1.8), empty, one and many items |
| [nest-per-row](nest-per-row.kav) | nest | positive | unique_by inside map |
| [chain-first-per-city](chain-first-per-city.kav) | chain | positive | unique_by, map, join |
| n/a | places | | a method call is an expression: nest and recipes show it in lambdas, loops and functions |
| [mix-with-features.cases.toml](mix-with-features.cases.toml) | mix | positive, 11 rows | a record method, a key from a guarded `match`, an optional field with `??`, a tuple key in `for`, an error function with `try`, a generic key function, a dict filled in `for`, tasks, a closure over a default argument, an example, union payloads in a test block |
| [edges.cases.toml](edges.cases.toml) | edges | positive, 6 rows | empty, one, one key, own keys, Unicode, tuples |
| [misuse-field-as-text](misuse-field-as-text.kav) | misuse | negative | a field's name given as text |
| n/a | fails | | unique_by fails only where its key does |
| [recipes-latest-price-per-item](recipes-latest-price-per-item.kav) | recipes | positive | the latest price of each item |
| [recipes-latest-message-per-chat](recipes-latest-message-per-chat.kav) | recipes | positive | the newest message from each sender |
| [recipes-first-booking-per-room](recipes-first-booking-per-room.kav) | recipes | positive | each room's earliest booking |
| n/a | stages | | the spec checks none of its values while compiling (1.8 covers operators, indexes and `unwrap`, not this method), so a literal list and one worked out while running give the same result in every stage |
| [conformance: unique-keeps-the-first-of-each](../../../conformance/14-standard-library/unique-keeps-the-first-of-each.kav) | basic | positive | the first text of each length |
| [conformance: distinct-names-unique](../../../conformance/14-standard-library/distinct-names-unique.kav) | misuse | negative | `distinct` names unique and unique_by |
