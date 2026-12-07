# std.tensor.assert_close

`tensor.assert_close(a, b, rel:, abs:, ulps:) ! NotClose`: fails unless the shapes match and each number is close. Spec [14.33](../../../../docs/spec/14-standard-library/33-tensor.md).

Experimental (spec [12.8](../../../../docs/spec/12-maintainability.md#128-stable-and-experimental-features)): it has `basic` cases only. The other categories wait until `std.tensor` is stable.

| Case | Category | Check | About |
|---|---|---|---|
| [basic-after-rounding](basic-after-rounding.kav) | basic | positive | tensors close enough |
