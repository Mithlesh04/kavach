# std.gpu.compare_exchange

`gpu.compare_exchange(xs[j], expected, new)` sets `new` when `xs[j]` is `expected`, and gives `(old, swapped)`. It works only in a `gpu kernel fn`, on an item of an `inout` list of `Int32`s or `UInt32`s, safely while other runs change it too. Spec [15.7](../../../../docs/spec/15-gpu/07-lists-kept-on-the-gpu.md#157-lists-kept-on-the-gpu).

Experimental (spec [12.8](../../../../docs/spec/12-maintainability.md#128-stable-and-experimental-features)): it has `basic` cases only.

| Case | Category | Check | About |
|---|---|---|---|
| [basic-only-one-run-claims](basic-only-one-run-claims.kav) | basic | positive | Only one of many runs finds the item still 0 and claims it, so one run is counted. |
| n/a | forms, layout, inputs, types, nest, chain, places, mix, edges, misuse, fails, recipes, stages | | kernels and atomics are experimental (spec 12.8): basic cases only until they are stable |
