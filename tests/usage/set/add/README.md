# set.add

`s.add(x: T)` puts `x` into the set; a value it holds already changes nothing and keeps its place. It changes the set, so like `push` it needs a `let`, and it works on a dict entry or a record's field too. A new value in a full set panics ([14.2](../../../../docs/spec/14-standard-library/02-built-in-methods.md), [2.2](../../../../docs/spec/02-types/02-collections.md)).

| Case | Category | Check | About |
|---|---|---|---|
| [basic-add-tags](basic-add-tags.kav) | basic | positive | a new tag, and one held already |
| n/a | forms | | it has one form: the method call |
| n/a | layout | | made by the tool from the other cases |
| [inputs-loop](inputs-loop.kav) | inputs | positive | values worked out in a loop |
| n/a | types | | the item types it takes are in edges and in the group's shapes matrix |
| [nest-on-record-field](nest-on-record-field.kav) | nest | positive | on a record's field |
| n/a | chain | | the spec gives add no result to chain |
| n/a | places | | a method call is an expression: nest and recipes show it in lambdas, loops and functions |
| n/a | mix | | the recipes use it with other features |
| [edges.cases.toml](edges.cases.toml) | edges | positive, 7 rows | empty, -0.0, tuples, lists, a full set, Unicode, none |
| [misuse-push](misuse-push.kav) | misuse | negative | `push` on a set |
| [fails-past-max](fails-past-max.kav) | fails | failure | a new value in a full set |
| [recipes-unique-visitors](recipes-unique-visitors.kav) | recipes | positive | unique visitors |
| n/a | stages | | a change is checked only while running: adding to a full set panics whether the value is known or not (2.2; 1.8 lists no compile check for it). The compile-time half, a literal past `max`, is [limits-past.cases.toml](../limits-past.cases.toml) |
| [conformance: set-changes-need-a-var](../../../conformance/14-standard-library/set-changes-need-a-var.kav) | misuse | negative | add on a `const` |
| [conformance: set-add-needs-the-item-type](../../../conformance/14-standard-library/set-add-needs-the-item-type.kav) | misuse | negative | a value of another type |
| [conformance: a-key-set-again-keeps-its-place](../../../conformance/02-types/a-key-set-again-keeps-its-place.kav) | edges | positive | a value added again keeps its place |
| [conformance: a-changing-method-on-a-dict-entry-changes-it](../../../conformance/02-types/a-changing-method-on-a-dict-entry-changes-it.kav) | nest | positive | add on a dict entry |
