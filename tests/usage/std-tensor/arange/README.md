# std.tensor.arange

`tensor.arange<T: Number>(start: T, end: T, step: T = T(1))`: `start + i * step` while below `end`. Spec [14.33](../../../../docs/spec/14-standard-library/33-tensor.md).

Experimental (spec [12.8](../../../../docs/spec/12-maintainability.md#128-stable-and-experimental-features)): it has `basic` cases only. The other categories wait until `std.tensor` is stable.

| Case | Category | Check | About |
|---|---|---|---|
| [basic-by-four](basic-by-four.kav) | basic | positive | numbers by a step |
| [basic-counting-down](basic-counting-down.kav) | basic | positive | a negative step: from 1.0 down to 0.25 |
| n/a | forms, layout, inputs, types, nest, chain, places, mix, edges, misuse, fails, recipes, stages | | experimental (spec 12.8): basic cases only until it is stable |
