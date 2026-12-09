# gpu kernel fn

`gpu kernel fn name(i: Int32, lists…, values…)` writes lists on the GPU. `gpu.run(kernel, n, args…)` runs it once for each number from 0 to `n - 1`; its `inout` lists change and stay in GPU memory. In it, `gpu.atomic_add`, `atomic_min`, `atomic_max` and `compare_exchange` change one item safely while other runs change it too. Spec [15.7](../../../../docs/spec/15-gpu/07-lists-kept-on-the-gpu.md#157-lists-kept-on-the-gpu), [14.24](../../../../docs/spec/14-standard-library/24-gpu.md).

The spec marks kernels and atomics *not built yet*: these cases are written from the spec, and each says `Known-bug: not built (spec 15.7)`, so the run expects them to fail until kernels are built.

| Case | Category | Check | About |
|---|---|---|---|
| [basic-writes-each-item](basic-writes-each-item.kav) | basic | positive | each run doubles its item |
| [mix-atomic-add-counts](mix-atomic-add-counts.kav) | mix | positive | runs count into two cells with `atomic_add` |
| [fails-index-out-of-range](fails-index-out-of-range.kav) | fails | failure | an index past the end panics |
| [misuse-atomic-outside-a-kernel](misuse-atomic-outside-a-kernel.kav) | misuse | negative | an atomic in a plain function |
| n/a | forms, places | | wait until kernels are built: an experimental item needs only `basic` |
