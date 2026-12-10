# ptr.alloc

`alloc(n)` gives `n` values of `T`, set to zero, from C's `calloc`; the type comes from where the result goes (`const p: Ptr<Int32> = alloc(4)`). It is allowed only inside `unsafe { … }`, in a package with `unsafe = true`, and runs in native code, so every case here is `Only: native`. Spec [6.4](../../../../docs/spec/06-memory.md#64-level-4-unsafe).

| Case | Category | Check | About |
|---|---|---|---|
| [basic-values-set-to-zero](basic-values-set-to-zero.kav) | basic | positive | three zeros |
| n/a | forms | | one way to write it: a function call |
| n/a | layout | | made by the tool from other cases |
| [places-in-a-safe-function](../../syntax/unsafe/places-in-a-safe-function.kav) | inputs | positive | a count worked out while running |
| [edges.cases.toml](../read/edges.cases.toml) | types | positive, 6 rows | zeroed memory of each type |
| [basic-record-through-a-pointer](../../syntax/unsafe/basic-record-through-a-pointer.kav) | types | positive | records laid out as C's structs |
| n/a | nest | | it gives a pointer, kept in a `const` by every case |
| n/a | chain | | it gives a pointer whose type comes from where it goes, so it is kept in a typed `const` first |
| [places-in-a-loop](../../syntax/unsafe/places-in-a-loop.kav) | places | positive | in a loop, each round |
| [mix-sizes-from-collections-and-functions.cases.toml](mix-sizes-from-collections-and-functions.cases.toml) | mix | positive, 6 rows | the count from a list, a dict or a `??` fallback; zeros counted in a function; a record of C fields; one block per round kept in a list |
| [edges.cases.toml](../read/edges.cases.toml) | edges | positive, 6 rows | memory never written is zero |
| [misuse-outside-unsafe](misuse-outside-unsafe.kav) | misuse | negative | outside `unsafe` |
| n/a | fails | | a failed `calloc` is not covered by 6.4 |
| [recipes-running-totals-in-a-buffer](../../syntax/unsafe/recipes-running-totals-in-a-buffer.kav) | recipes | positive | a buffer the size of a list |
| [recipes-a-grid-of-cells](recipes-a-grid-of-cells.kav) | recipes | positive | a grid kept row after row |
| [recipes-histogram-of-scores](recipes-histogram-of-scores.kav) | recipes | positive | counts in buckets that start at zero |
| n/a | stages | | nothing in it is known while compiling; under `kavach run` the interpreter stops at the first pointer operation, as [read-volatile](../read-volatile/README.md)'s stages case shows, and `kavach test` runs raw memory in native code |
