# list.push

`xs.push(x: T)` adds `x` at the end of the list and gives nothing. It changes the list, so it needs a `let`; on a full list with a limit it panics ([2.2](../../../../docs/spec/02-types/02-collections.md)).

| Case | Category | Check | About |
|---|---|---|---|
| [basic-add-to-end](basic-add-to-end.kav) | basic | positive | push one item |
| n/a | forms | | it has one form: the method call |
| n/a | layout | | made by the tool from the other cases |
| [inputs.cases.toml](inputs.cases.toml) | inputs | positive, 5 rows | literal, expression, own item, method result, optional with ?? |
| n/a | types | | the item types it takes are in edges and in the group's shapes matrix |
| [nest-on-an-item](nest-on-an-item.kav) | nest | positive | `rows[#1].push(9)` |
| n/a | chain | | push gives nothing, so nothing can follow it |
| [places-in-a-loop](places-in-a-loop.kav) | places | positive | push in a for loop |
| n/a | mix | | the recipes use it with other features |
| [edges.cases.toml](edges.cases.toml) | edges | positive, 7 rows | empty, inferred item type, last room, Unicode, list, none, largest UInt8 |
| [misuse-wrong-item-type](misuse-wrong-item-type.kav) | misuse | negative | text onto a list of numbers |
| [recipes-collect-form-errors](recipes-collect-form-errors.kav) | recipes | positive | errors collected from a form |
| n/a | stages | | the spec gives push no compile-time check: a push onto a full list panics (2.2, 1.8 lists no push), see limits-full.cases.toml |
| [conformance: a-push-past-a-limit-in-the-type-panics](../../../conformance/02-types/a-push-past-a-limit-in-the-type-panics.kav) | fails | failure | push onto a full list |
| [conformance: a-changing-method-on-a-missing-dict-key-panics](../../../conformance/02-types/a-changing-method-on-a-missing-dict-key-panics.kav) | fails | failure | push on a missing dict entry |
| [conformance: collections-change-in-place](../../../conformance/02-types/collections-change-in-place.kav) | nest | positive | push on a record's field |
