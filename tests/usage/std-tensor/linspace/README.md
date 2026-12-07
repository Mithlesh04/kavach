# std.tensor.linspace

`tensor.linspace<T: Floating>(start: T, end: T, count: Int)`: `count` numbers from `start` to `end`, both included. Spec [14.33](../../../../docs/spec/14-standard-library/33-tensor.md).

Experimental (spec [12.8](../../../../docs/spec/12-maintainability.md#128-stable-and-experimental-features)): it has `basic` cases only. The other categories wait until `std.tensor` is stable.

| Case | Category | Check | About |
|---|---|---|---|
| [basic-five-from-zero-to-two](basic-five-from-zero-to-two.kav) | basic | positive | evenly spaced numbers |
