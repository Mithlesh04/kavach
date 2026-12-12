# std.gpu.atomic_min

`gpu.atomic_min(xs[j], v)` sets `xs[j]` to `xs[j].min(v)` and gives the old value. It works only in a `gpu kernel fn`, on an item of an `inout` list of `Int32`s or `UInt32`s, safely while other runs change it too. Spec [15.7](../../../../docs/spec/15-gpu/07-lists-kept-on-the-gpu.md#157-lists-kept-on-the-gpu).

Experimental (spec [12.8](../../../../docs/spec/12-maintainability.md#128-stable-and-experimental-features)): it has `basic` cases only.

| Case | Category | Check | About |
|---|---|---|---|
| [basic-the-smallest-value](basic-the-smallest-value.kav) | basic | positive | Many runs keep the smallest of their values in one item. |
| n/a | forms, layout, inputs, types, nest, chain, places, mix, edges, misuse, fails, recipes, stages | | kernels and atomics are experimental (spec 12.8): basic cases only until they are stable |
