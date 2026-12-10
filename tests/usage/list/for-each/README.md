# list.for_each

`items.for_each(f: fn(T))` calls `f` on every item, in order, for what it does, and gives nothing: `names.for_each(n => print(n))` ([14.2](../../../../docs/spec/14-standard-library/02-built-in-methods.md)).

| Case | Category | Check | About |
|---|---|---|---|
| [basic-greet-each](basic-greet-each.kav) | basic | positive | greet two names |
| n/a | forms | | it has one form: the method call |
| n/a | layout | | made by the tool from the other cases |
| [inputs-block-lambda](inputs-block-lambda.kav) | inputs | positive | a lambda with a block body |
| [inputs-call-result](inputs-call-result.kav) | inputs | positive | a list from a call, a lambda calling a function |
| n/a | types | | the item types it takes are in edges and in the group's shapes matrix |
| [nest-for-each-in-for-each](nest-for-each-in-for-each.kav) | nest | positive | every cell of a grid |
| [chain-after-filter-and-sort](chain-after-filter-and-sort.kav) | chain | positive | filter, sort, for_each |
| n/a | places | | a method call is an expression: nest and recipes show it in lambdas, loops and functions |
| [mix-with-features.cases.toml](mix-with-features.cases.toml) | mix | positive, 10 rows | `match` in the lambda, a `Shared` update, optionals with `if let`, a named function on dict pairs, a channel in a task, `try` in the lambda, a generic bound, a method, a test block, a range |
| [edges.cases.toml](edges.cases.toml) | edges | positive, 6 rows | one item of each kind: text, Char, tuple, list, none, Float |
| [misuse-camel-case](misuse-camel-case.kav) | misuse | negative | `forEach` |
| [misuse-result-used](misuse-result-used.kav) | misuse | negative | keeping for_each's result |
| n/a | fails | | for_each fails only where its lambda does |
| [recipes-print-warnings](recipes-print-warnings.kav) | recipes | positive | a warning line for each failing service |
| [recipes-fee-reminders](recipes-fee-reminders.kav) | recipes | positive | a reminder for each member who owes |
| [recipes-print-a-price-menu](recipes-print-a-price-menu.kav) | recipes | positive | each menu printed cheapest first, with dot leaders |
| n/a | stages | | it has no `require` on a number and never fails itself, so values known while compiling give nothing different from values worked out while running (1.8, 7.7) |
| [conformance: lists-and-sets-walk-with-for-each-and-find-index](../../../conformance/14-standard-library/lists-and-sets-walk-with-for-each-and-find-index.kav) | inputs | positive | a named function, a slice, records, dicts, an empty list |
| [conformance: each-names-for-each](../../../conformance/14-standard-library/each-names-for-each.kav) | misuse | negative | `each` |
