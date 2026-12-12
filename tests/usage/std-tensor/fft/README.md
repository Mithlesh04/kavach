# std.tensor.Tensor.fft

`t.fft(axis: Int? = none) -> Spectrum<T>`: the discrete Fourier transform, not scaled. Spec [14.33](../../../../docs/spec/14-standard-library/33-tensor.md).

Experimental (spec [12.8](../../../../docs/spec/12-maintainability.md#128-stable-and-experimental-features)): it has `basic` cases only. The other categories wait until `std.tensor` is stable.

| Case | Category | Check | About |
|---|---|---|---|
| [basic-of-a-constant](basic-of-a-constant.kav) | basic | positive | the discrete Fourier transform |
| [basic-keeps-a-negative-zero](basic-keeps-a-negative-zero.kav) | basic | positive | the fft of [-0.0] keeps its sign |
| n/a | forms, layout, inputs, types, nest, chain, places, mix, edges, misuse, fails, recipes, stages | | experimental (spec 12.8): basic cases only until it is stable |
