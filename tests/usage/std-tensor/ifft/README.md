# std.tensor.Spectrum.ifft

`s.ifft(axis: Int? = none) -> Spectrum<T>`: the inverse transform, divided by the length. Spec [14.33](../../../../docs/spec/14-standard-library/33-tensor.md).

Experimental (spec [12.8](../../../../docs/spec/12-maintainability.md#128-stable-and-experimental-features)): it has `basic` cases only. The other categories wait until `std.tensor` is stable.

| Case | Category | Check | About |
|---|---|---|---|
| [basic-back-to-the-signal](basic-back-to-the-signal.kav) | basic | positive | the inverse transform |
| [basic-undoes-the-fft](basic-undoes-the-fft.kav) | basic | positive | the spec example: fft, then ifft |
| n/a | forms, layout, inputs, types, nest, chain, places, mix, edges, misuse, fails, recipes, stages | | experimental (spec 12.8): basic cases only until it is stable |
