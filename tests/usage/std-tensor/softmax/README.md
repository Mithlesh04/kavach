# std.tensor.Tensor.softmax

`t.softmax(axis: Int? = none)`: each number's `exp` over the sum of its lane's. Spec [14.33](../../../../docs/spec/14-standard-library/33-tensor.md).

Experimental (spec [12.8](../../../../docs/spec/12-maintainability.md#128-stable-and-experimental-features)): it has `basic` cases only. The other categories wait until `std.tensor` is stable.

| Case | Category | Check | About |
|---|---|---|---|
| [basic-two-equal-numbers](basic-two-equal-numbers.kav) | basic | positive | numbers into probabilities |
