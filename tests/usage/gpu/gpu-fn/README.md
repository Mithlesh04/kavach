# gpu fn

`gpu fn name(…) -> T { … }` marks a function that may run on the GPU. It takes and gives only `Float32`, `Int32`, `UInt32`, `Bool`, and records and tuples of 1 to 16 of them, and its body uses only what 15.1 lists. Called directly it runs on the CPU; given to `map` it may run on the GPU, with the same results. Inside it there is no `Int`, so a shift's amount has the type of what it shifts (1.8). Spec [15.1](../../../../docs/spec/15-gpu/01-gpu-fn.md#151-gpu-fn), [1.8](../../../../docs/spec/01-basics/08-operators.md).

Whole numbers, and `+`, `-`, `*` on `Float32` values that are exact, give the same bits on the GPU and the CPU (15.2), so these cases print exact results. `gpu fn` is stable (spec [12.8](../../../../docs/spec/12-maintainability.md#128-stable-and-experimental-features) lists only drawing, kernels and atomics), so it has every category.

| Case | Category | Check | About |
|---|---|---|---|
| [basic-maps-whole-numbers](basic-maps-whole-numbers.kav) | basic | positive | `map` of `Int32`s |
| [forms-called-directly-or-mapped](forms-called-directly-or-mapped.kav) | forms | positive | by name in `map`, through a lambda, called directly |
| n/a | layout | | made by the tool from the other cases; no line break changes a `gpu fn`'s meaning |
| [inputs.cases.toml](inputs.cases.toml) | inputs | positive, 5 rows | called directly with a literal, a constant, an expression, a call's result, a conversion |
| [types-each-gpu-type.cases.toml](types-each-gpu-type.cases.toml) | types | positive, 5 rows | each of the four types, and a tuple |
| [types-shift-amount-has-the-items-type](types-shift-amount-has-the-items-type.kav) | types | positive | a `UInt32` shifted by a `UInt32` |
| [nest-in-a-condition](nest-in-a-condition.kav) | nest | positive | its result in another call, an `if` and a template |
| [chain-a-record-through-two-steps](chain-a-record-through-two-steps.kav) | chain | positive | a record fed back in, and two `map`s |
| [places-called-from-a-gpu-fn](places-called-from-a-gpu-fn.kav) | places | positive | called from another `gpu fn` |
| [places-in-a-task](places-in-a-task.kav) | places | positive | its `map` in a spawned task |
| [mix-with-control-flow.cases.toml](mix-with-control-flow.cases.toml) | mix | positive, 6 rows | `if`, `while`, `for` over a range, `return`, `clamp`, a tuple in its body |
| [mix-results-in-records-dicts-and-a-match](mix-results-in-records-dicts-and-a-match.kav) | mix | positive | its results in records and a dict, a `match` with a guard, `??` |
| [edges.cases.toml](edges.cases.toml) | edges | positive, 5 rows | the smallest and largest `Int32` and `UInt32` through `clamp` |
| [edges-a-loop-of-no-rounds](edges-a-loop-of-no-rounds.kav) | edges | positive | `for` over `0..0` |
| [misuse-for-over-a-list](misuse-for-over-a-list.kav) | misuse | negative | `for` over a list |
| [misuse-log10-is-not-there](misuse-log10-is-not-there.kav) | misuse | negative | a `math` function 15.1 doesn't list |
| [misuse-shift-by-another-type](misuse-shift-by-another-type.kav) | misuse | negative | a `UInt32` shifted by an `Int32` |
| [fails-division-by-zero-item](fails-division-by-zero-item.kav) | fails | failure | dividing by an item that is 0 panics |
| [recipes-brighten-a-row-of-pixels](recipes-brighten-a-row-of-pixels.kav) | recipes | positive | brighten grey levels and count the white ones |
| [stages-known-overflow-is-a-compile-error](stages-known-overflow-is-a-compile-error.kav) | stages | negative | a typed constant that overflows, known while compiling |
| [stages-overflow-worked-out-panics](stages-overflow-worked-out-panics.kav) | stages | failure | the same overflow worked out while running panics |

Already in the conformance tests: `while` and `if` together (`gpu-fn-uses-while-if-and-return`), two lists through `collections.zip` (`gpu-maps-records-and-tuples`); no `match`, recursion, text, lists, maps, `!`, `inout`, capabilities or 64-bit types; records of at most 16 fields; the math functions it may use ([tests/conformance/15-gpu](../../../conformance/15-gpu/README.md)).
