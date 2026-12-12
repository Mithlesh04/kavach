# gpu kernel fn

`gpu kernel fn name(i: Int32, lists…, values…)` writes lists on the GPU. `gpu.run(kernel, n, args…)` runs it once for each number from 0 to `n - 1`; its `inout` lists change and stay in GPU memory. In it, `gpu.atomic_add`, `atomic_min`, `atomic_max` and `compare_exchange` change one item safely while other runs change it too. Spec [15.7](../../../../docs/spec/15-gpu/07-lists-kept-on-the-gpu.md#157-lists-kept-on-the-gpu), [14.24](../../../../docs/spec/14-standard-library/24-gpu.md).

Kernels and atomics are experimental (spec [12.8](../../../../docs/spec/12-maintainability.md#128-stable-and-experimental-features)): the cases below were written before that rule, and new ones are `basic` only.

| Case | Category | Check | About |
|---|---|---|---|
| [basic-writes-each-item](basic-writes-each-item.kav) | basic | positive | each run doubles its item |
| [mix-atomic-add-counts](mix-atomic-add-counts.kav) | mix | positive | runs count into two cells with `atomic_add` |
| [fails-index-out-of-range](fails-index-out-of-range.kav) | fails | failure | an index past the end panics |
| [misuse-atomic-outside-a-kernel](misuse-atomic-outside-a-kernel.kav) | misuse | negative | an atomic in a plain function |
| n/a | forms, layout, inputs, types, nest, chain, places, edges, recipes, stages | | experimental (spec 12.8): basic cases only until it is stable |
