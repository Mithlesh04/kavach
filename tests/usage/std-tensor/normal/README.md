# std.tensor.normal

`tensor.normal<T: Floating>(shape: [Int], mean: T = 0.0, std: T = 1.0) uses Random`: numbers from the normal distribution, by Box–Muller. Spec [14.33](../../../../docs/spec/14-standard-library/33-tensor.md).

Experimental (spec [12.8](../../../../docs/spec/12-maintainability.md#128-stable-and-experimental-features)): it has `basic` cases only. The other categories wait until `std.tensor` is stable.

| Case | Category | Check | About |
|---|---|---|---|
| [basic-repeats-under-a-seed](basic-repeats-under-a-seed.kav) | basic | positive | numbers from the normal distribution |
