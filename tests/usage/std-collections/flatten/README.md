# std.collections.flatten

`collections.flatten(lists: [[T]]) -> [T]`: the items of all the lists, in order. Spec [14.9](../../../../docs/spec/14-standard-library/09-text-and-collections.md).

| Case | Category | Check | About |
|---|---|---|---|
| [basic-lists-of-orders](basic-lists-of-orders.kav) | basic | positive | two lists of text |
| n/a | forms | | one way to write it: `collections.flatten(lists)` |
| n/a | layout | | made by the tool from other cases |
| [inputs-lists-made-by-map](inputs-lists-made-by-map.kav) | inputs | positive | lists made by `map` |
| n/a | types | | generic over the item type: text, numbers and lists are in other cases |
| [nest-in-a-length](nest-in-a-length.kav) | nest | positive | its length in a message |
| [chain-chunks-then-flatten](chain-chunks-then-flatten.kav) | chain | positive | the chunks flattened back |
| [places-in-a-module-constant](places-in-a-module-constant.kav) | places | positive | a module constant |
| [mix-the-fields-of-records](mix-the-fields-of-records.kav) | mix | positive | records' list fields, then `sum` |
| [mix-dict-lists-read-with-a-default.cases.toml](mix-dict-lists-read-with-a-default.cases.toml) | mix | positive, 4 rows | a dict's lists read with `get` and `??`, a `for` with `if` |
| [mix-optional-list-fields-and-a-guard.cases.toml](mix-optional-list-fields-and-a-guard.cases.toml) | mix | positive, 4 rows | records with an optional list field, a `match` guard, `continue` |
| [mix-a-generic-count-in-a-task.cases.toml](mix-a-generic-count-in-a-task.cases.toml) | mix | positive, 4 rows | a generic function with a `Comparable` bound, a module constant, a spawned task |
| [mix-example-lines](mix-example-lines.kav) | mix | positive | `example` lines, `unique` and `sort` |
| [edges.cases.toml](edges.cases.toml) | edges | positive, 3 rows | empty lists, one list |
| [edges-one-level-only](edges-one-level-only.kav) | edges | positive | one level only |
| [misuse-a-flat-list](misuse-a-flat-list.kav) | misuse | negative | a flat list |
| n/a | fails | | it has no contract: any list of lists is flattened |
| [recipes-every-tag-once](recipes-every-tag-once.kav) | recipes | positive | every tag of every post, once |
| [recipes-students-in-a-school](recipes-students-in-a-school.kav) | recipes | positive | every student of every class, and the empty classes |
| [recipes-pick-list](recipes-pick-list.kav) | recipes | positive | a warehouse pick list from many orders |
| n/a | stages | | no contract: known and worked-out lists give the same items at every stage |
