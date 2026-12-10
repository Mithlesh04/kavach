# list.swap

`xs.swap(i: Int, j: Int)` swaps the items at positions `i` and `j`, in place, and gives nothing. It needs a `let`; it works on an item, a field or a dict entry too; an index out of range panics as `xs[i]` does ([2.2](../../../../docs/spec/02-types/02-collections.md), [14.2](../../../../docs/spec/14-standard-library/02-built-in-methods.md)).

| Case | Category | Check | About |
|---|---|---|---|
| [basic-reorder](basic-reorder.kav) | basic | positive | swap the first two |
| n/a | forms | | it has one form: the method call |
| n/a | layout | | made by the tool from the other cases |
| [inputs.cases.toml](inputs.cases.toml) | inputs | positive, 5 rows | literals, length arithmetic, index_of result, item arithmetic, same position |
| [types.matrix.toml](types.matrix.toml) | types | positive, matrix | every built-in value type but the floats (their `==` warns); two items and one; an empty list is left out, as `swap(0, 0)` on a list known to be empty is a compile error (1.8) |
| [types-float.matrix.toml](types-float.matrix.toml) | types | warning, matrix | `Float` and `Float32`, whose `==` warns (1.8); two items and one; an empty list is left out, as `swap(0, 0)` on a list known to be empty is a compile error (1.8) |
| [nest-on-a-record-field](nest-on-a-record-field.kav) | nest | positive | `team.order.swap(0, 1)` |
| n/a | chain | | swap gives nothing, so nothing can follow it |
| [places-in-a-loop](places-in-a-loop.kav) | places | positive | reverse in place in a for loop |
| [mix-with-features.cases.toml](mix-with-features.cases.toml) | mix | positive, 11 rows | match arms with guards, a bubble sort in `while` and `for`, dict entries in a loop, an item of a record field, a generic function, an `inout` parameter, a task, a position from `if let`, a test block, a `max` limit kept, an example |
| [edges.cases.toml](edges.cases.toml) | edges | positive, 8 rows | one item, two, Unicode, nested, fixed length, full limited |
| [misuse-python-swap](misuse-python-swap.kav) | misuse | negative | `a[0], a[1] = a[1], a[0]` is refused |
| [misuse-wrong-index-type](misuse-wrong-index-type.kav) | misuse | negative | text positions are refused |
| [recipes-move-a-song-up](recipes-move-a-song-up.kav) | recipes | positive | a song moved up a playlist |
| [recipes-bubble-sort](recipes-bubble-sort.kav) | recipes | positive | a list sorted by swapping neighbours |
| [recipes-reverse-a-word-in-place](recipes-reverse-a-word-in-place.kav) | recipes | positive | a word reversed by swapping from both ends |
| n/a | stages | | the spec gives swap no compile-time check for its indexes: 2.2 shows an index past the end as a panic, as `xs[i]` gives it |
| [conformance: swap-changes-two-items-in-place](../../../conformance/02-types/swap-changes-two-items-in-place.kav) | basic | positive | swap in place |
| [conformance: swap-needs-a-let](../../../conformance/02-types/swap-needs-a-let.kav) | misuse | negative | swap on a const |
| [conformance: swap-out-of-range-panics](../../../conformance/02-types/swap-out-of-range-panics.kav) | fails | failure | an index out of range |
| [conformance: swap-works-on-an-item-and-a-dict-entry](../../../conformance/02-types/swap-works-on-an-item-and-a-dict-entry.kav) | nest | positive | on an item and a dict entry |
| [conformance: swapping-an-item-with-itself-changes-nothing](../../../conformance/02-types/swapping-an-item-with-itself-changes-nothing.kav) | edges | positive | swap(i, i) |
