# std.tensor.broadcasting

`a + b` and the other item-by-item operators, after broadcasting `a` and `b` to one shape, as NumPy does. Spec [14.33](../../../../docs/spec/14-standard-library/33-tensor.md).

Experimental (spec [12.8](../../../../docs/spec/12-maintainability.md#128-stable-and-experimental-features)): it has `basic` cases only. The other categories wait until `std.tensor` is stable.

| Case | Category | Check | About |
|---|---|---|---|
| [basic-a-row-added-to-each-row](basic-a-row-added-to-each-row.kav) | basic | positive | item by item across shapes |
