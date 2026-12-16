# list.insert

`xs.insert(at, item)` puts `item` before position `at`; the items from there on move up by one. With `at` equal to the length it adds the item at the end. It gives nothing, and changes the list, so it needs a `let`. A position out of range panics, as does a full list ([2.2](../../../../docs/spec/02-types/02-collections.md), [14.2](../../../../docs/spec/14-standard-library/02-built-in-methods.md)).

| Case | Category | Check | About |
|---|---|---|---|
| [basic-in-the-middle](basic-in-the-middle.kav) | basic | positive | one name between two |
| n/a | forms | | it has one form: the method call |
| n/a | layout | | made by the tool from the other cases |
| [inputs.cases.toml](inputs.cases.toml) | inputs | positive, 6 rows | consts, a position found by value, the length as the position; on an item, a dict's entry and a field |
| [types.matrix.toml](types.matrix.toml) | types | positive, matrix | every type of values.toml × into an empty list, at the start, in the middle, at the end, pairwise |
| [nest-the-item-from-another-list](nest-the-item-from-another-list.kav) | nest | positive | the item is what another list's `remove` gives |
| n/a | chain | | insert gives nothing, so nothing can follow it |
| [places.cases.toml](places.cases.toml) | places | positive, 3 rows | a `for` loop, a method, a `match` arm |
| [mix-kept-sorted](mix-kept-sorted.kav) | mix | positive | `find_index` with `??` keeps a list sorted |
| [edges.cases.toml](edges.cases.toml) | edges | positive, 6 rows | an empty list, the last room, an empty list as the item, `none`, another script, the largest `UInt8` |
| [misuse.cases.toml](misuse.cases.toml) | misuse | negative, 3 rows | on a `const`, an item of another type, no position |
| [fails.cases.toml](fails.cases.toml) | fails | failure, 3 rows | a position past the length or below zero, a full list |
| [recipes-a-title-and-a-total](recipes-a-title-and-a-total.kav) | recipes | positive | a report's title first and its total last |
| [stages-known-positions.cases.toml](stages-known-positions.cases.toml) | stages | negative, 2 rows | a known position that is certain to be wrong is a compile error |
| [conformance: insert-puts-an-item-before-a-position](../../../conformance/02-types/insert-puts-an-item-before-a-position.kav) | types | conformance | records, lists and text of every size |
