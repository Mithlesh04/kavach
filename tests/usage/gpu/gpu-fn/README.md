# gpu fn

`gpu fn name(…) -> T { … }` marks a function that may run on the GPU. It takes and gives only `Float32`, `Int32`, `UInt32`, `Bool`, and records and tuples of 1 to 16 of them, and its body uses only what 15.1 lists. Called directly it runs on the CPU; given to `map` it may run on the GPU, with the same results. Spec [15.1](../../../../docs/spec/15-gpu/01-gpu-fn.md#151-gpu-fn).

Whole numbers, and `+`, `-`, `*` on `Float32` values that are exact, give the same bits on the GPU and the CPU (15.2), so these cases print exact results.

| Case | Category | Check | About |
|---|---|---|---|
| [basic-maps-whole-numbers](basic-maps-whole-numbers.kav) | basic | positive | `map` of `Int32`s |
| [types-each-gpu-type.cases.toml](types-each-gpu-type.cases.toml) | types | positive, 5 rows | each of the four types, and a tuple |
| [places-called-from-a-gpu-fn](places-called-from-a-gpu-fn.kav) | places | positive | called from another `gpu fn` |
| [places-in-a-task](places-in-a-task.kav) | places | positive | its `map` in a spawned task |
| [misuse-for-over-a-list](misuse-for-over-a-list.kav) | misuse | negative | `for` over a list |
| [misuse-log10-is-not-there](misuse-log10-is-not-there.kav) | misuse | negative | a `math` function 15.1 doesn't list |

Already in the conformance tests: `while` and `if` together (`gpu-fn-uses-while-if-and-return`), two lists through `collections.zip` (`gpu-maps-records-and-tuples`); no `match`, recursion, text, lists, maps, `!`, `inout`, capabilities or 64-bit types; records of at most 8 fields; the math functions it may use ([tests/conformance/15-gpu](../../../conformance/15-gpu/README.md)).
