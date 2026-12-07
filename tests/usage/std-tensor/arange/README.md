# std.tensor.arange

`tensor.arange<T: Number>(start: T, end: T, step: T = T(1))`: `start + i * step` while below `end`. Spec [14.33](../../../../docs/spec/14-standard-library/33-tensor.md).

Experimental (spec [12.8](../../../../docs/spec/12-maintainability.md#128-stable-and-experimental-features)): it has `basic` cases only. The other categories wait until `std.tensor` is stable.

| Case | Category | Check | About |
|---|---|---|---|
| [basic-by-four](basic-by-four.kav) | basic | positive | numbers by a step |
