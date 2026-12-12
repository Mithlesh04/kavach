# std.tensor.Tensor.split

`t.split(count: Int, axis: Int = 0) -> [Tensor<T>]`: `count` equal parts. Spec [14.33](../../../../docs/spec/14-standard-library/33-tensor.md).

Experimental (spec [12.8](../../../../docs/spec/12-maintainability.md#128-stable-and-experimental-features)): it has `basic` cases only. The other categories wait until `std.tensor` is stable.

| Case | Category | Check | About |
|---|---|---|---|
| [basic-in-two](basic-in-two.kav) | basic | positive | equal parts |
| [basic-in-three](basic-in-three.kav) | basic | positive | three parts; the second one |
| n/a | forms, layout, inputs, types, nest, chain, places, mix, edges, misuse, fails, recipes, stages | | experimental (spec 12.8): basic cases only until it is stable |
