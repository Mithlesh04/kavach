# std.collections.chunks

`collections.chunks(items: [T], size: Int) -> [[T]]`: the items in lists of `size`, the last one possibly shorter; `size` must be above 0 (a contract). Spec [14.9](../../../../docs/spec/14-standard-library/09-text-and-collections.md).

| Case | Category | Check | About |
|---|---|---|---|
| [basic-pages-of-three](basic-pages-of-three.kav) | basic | positive | text items in threes |
| n/a | forms | | one way to write it: `collections.chunks(items, size)` |
| n/a | layout | | made by the tool from other cases |
| [inputs-size-from-a-variable](inputs-size-from-a-variable.kav) | inputs | positive | a mapped range, a variable |
| n/a | types | | generic over the item type: text and numbers are in other cases |
| [nest-number-of-pages](nest-number-of-pages.kav) | nest | positive | its length in a message |
| [chain-sum-each-chunk](chain-sum-each-chunk.kav) | chain | positive | `map`, then `sum` |
| [places-in-a-spawned-task](places-in-a-spawned-task.kav) | places | positive | the call a task runs |
| [mix-numbered-pages](mix-numbered-pages.kav) | mix | positive | `for` with `enumerate` |
| [edges.cases.toml](edges.cases.toml) | edges | positive, 4 rows | size 1, an exact fit, one item, the whole length |
| [misuse-the-arguments-swapped](misuse-the-arguments-swapped.kav) | misuse | negative | size first |
| [conformance: chunks-of-size-zero-panics](../../../conformance/14-standard-library/chunks-of-size-zero-panics.kav) | fails | conformance | a size of 0 panics |
| [recipes-batch-ids-for-a-request](recipes-batch-ids-for-a-request.kav) | recipes | positive | ids sent in batches |
| n/a | stages | | not yet: 14.9 gives `chunks` no `require` on `size`, so whether a known size of 0 is refused while compiling (7.7) is not specified (open question) |

Empty input and a size past the length: conformance [collections-module-takes-empty-lists](../../../conformance/14-standard-library/collections-module-takes-empty-lists.kav).
