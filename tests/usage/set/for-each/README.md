# set.for_each

`s.for_each(f: fn(T))` calls `f` on every value, in insertion order, for what it does, and gives nothing, as for a list ([14.2](../../../../docs/spec/14-standard-library/02-built-in-methods.md)).

| Case | Category | Check | About |
|---|---|---|---|
| [basic-print-each](basic-print-each.kav) | basic | positive | each tag printed once |
| n/a | forms | | it has one form: the method call |
| n/a | layout | | made by the tool from the other cases |
| [inputs-named-function](inputs-named-function.kav) | inputs | positive | a named function |
| n/a | types | | the item types it takes are in edges and in the group's shapes matrix |
| [nest-in-for-each](nest-in-for-each.kav) | nest | positive | for_each inside for_each |
| n/a | chain | | it gives nothing to chain |
| n/a | places | | a method call is an expression: nest and recipes show it in lambdas, loops and functions |
| [mix-nested-in-a-dict-loop.cases.toml](mix-nested-in-a-dict-loop.cases.toml) | mix | positive, 4 rows | each set of a dict, in a `for` loop, a lambda over the key |
| [edges.cases.toml](edges.cases.toml) | edges | positive, 4 rows | one, equal values, Unicode, none |
| [edges-empty](edges-empty.kav) | edges | positive | an empty set calls nothing |
| [misuse-for-each-camel](misuse-for-each-camel.kav) | misuse | negative | `forEach` names `for_each` |
| n/a | fails | | it fails only where its lambda does |
| [recipes-send-invites](recipes-send-invites.kav) | recipes | positive | one invite for each guest |
| [recipes-print-a-checklist](recipes-print-a-checklist.kav) | recipes | positive | a checklist with the done steps ticked |
| [recipes-notify-watchers](recipes-notify-watchers.kav) | recipes | positive | each watcher of a document told of a change |
| n/a | stages | | the spec checks none of its values while compiling (1.8 covers operators, indexes and `unwrap`, not this method), so values known while compiling and values worked out while running give the same result in every stage |
| [conformance: lists-and-sets-walk-with-for-each-and-find-index](../../../conformance/14-standard-library/lists-and-sets-walk-with-for-each-and-find-index.kav) | basic | positive | for_each on a set |
