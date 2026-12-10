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
| [mix-records-optionals-and-a-guard.cases.toml](mix-records-optionals-and-a-guard.cases.toml) | mix | positive, 4 rows | records with an optional field, `?.` and `??`, `for` with `enumerate`, a `match` guard |
| [mix-fail-try-catch-and-a-while.cases.toml](mix-fail-try-catch-and-a-while.cases.toml) | mix | positive, 4 rows | `require`, `fail`, `try`, a `while` loop, `catch` with a fallback, `match` on each error |
| [mix-a-generic-total-in-a-task.cases.toml](mix-a-generic-total-in-a-task.cases.toml) | mix | positive, 5 rows | a generic function with a `Number` bound, a module constant, a lambda, a spawned task |
| [mix-rows-in-a-test-block](mix-rows-in-a-test-block.kav) | mix | positive | `require`, `join` in a lambda, a `test` block, a `for` loop |
| [edges.cases.toml](edges.cases.toml) | edges | positive, 4 rows | size 1, an exact fit, one item, the whole length |
| [misuse-the-arguments-swapped](misuse-the-arguments-swapped.kav) | misuse | negative | size first |
| [conformance: chunks-of-size-zero-panics](../../../conformance/14-standard-library/chunks-of-size-zero-panics.kav) | fails | conformance | a size of 0 panics |
| [recipes-batch-ids-for-a-request](recipes-batch-ids-for-a-request.kav) | recipes | positive | ids sent in batches |
| [recipes-photo-grid](recipes-photo-grid.kav) | recipes | positive | photos laid out in rows of two |
| [recipes-pages-of-results](recipes-pages-of-results.kav) | recipes | positive | one page of search results, or none past the end |
| [stages-a-known-size-of-zero](stages-a-known-size-of-zero.kav) | stages | negative | a size of 0 known while compiling breaks `require size > 0`: refused (7.7) |

Empty input and a size past the length: conformance [collections-module-takes-empty-lists](../../../conformance/14-standard-library/collections-module-takes-empty-lists.kav).
