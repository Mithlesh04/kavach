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
| [edges.cases.toml](edges.cases.toml) | edges | positive, 3 rows | empty lists, one list |
| [edges-one-level-only](edges-one-level-only.kav) | edges | positive | one level only |
| [misuse-a-flat-list](misuse-a-flat-list.kav) | misuse | negative | a flat list |
| n/a | fails | | it has no contract: any list of lists is flattened |
| [recipes-every-tag-once](recipes-every-tag-once.kav) | recipes | positive | every tag of every post, once |
| n/a | stages | | no contract: known and worked-out lists give the same items at every stage |
