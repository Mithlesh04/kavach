# std.tensor.Tensor.percentile

`t.percentile(q: Float)`: the `q`th percentile, by linear interpolation, as NumPy's default. Spec [14.33](../../../../docs/spec/14-standard-library/33-tensor.md).

Experimental (spec [12.8](../../../../docs/spec/12-maintainability.md#128-stable-and-experimental-features)): it has `basic` cases only. The other categories wait until `std.tensor` is stable.

| Case | Category | Check | About |
|---|---|---|---|
| [basic-the-first-quartile](basic-the-first-quartile.kav) | basic | positive | a percentile |
| [basic-the-median-between-two](basic-the-median-between-two.kav) | basic | positive | the 50th, between the two middle numbers |
| n/a | forms, layout, inputs, types, nest, chain, places, mix, edges, misuse, fails, recipes, stages | | experimental (spec 12.8): basic cases only until it is stable |
