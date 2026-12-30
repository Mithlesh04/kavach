# std.tensor.Tensor.index_set

`t[i, j] = v`: changes that number; `t` must be a `let`. Spec [14.33](../../../../docs/spec/14-standard-library/33-tensor/README.md).

Experimental (spec [12.8](../../../../docs/spec/12-maintainability.md#128-stable-and-experimental-features)): it is covered in every category, as a stable item is, and its cases are rewritten when it changes ([format.md](../../format.md)).

| Case | Category | Check | About |
|---|---|---|---|
| [basic-one-number](basic-one-number.kav) | basic | positive | changing one number |
| [forms-from-the-end](forms-from-the-end.kav) | forms | positive | a number is changed by its place counted from the start or, with #, from the end; both change the same number |
| n/a | layout | | made by the tool from the other cases (format.md); no line break changes what the call means |
| [inputs-place-and-value-worked-out](inputs-place-and-value-worked-out.kav) | inputs | positive | the place and the new number come from a function and an expression |
| [types-float32-bool-decimal](types-float32-bool-decimal.kav) | types | positive | a number is set in tensors of Float32, Bool and Decimal, each keeping its item type |
| n/a | nest | | an assignment is a statement: it gives no value to put inside another expression |
| n/a | chain | | an assignment is a statement: it gives no value to call a method on |
| [places-in-a-loop](places-in-a-loop.kav) | places | positive | numbers are set one by one in a for loop over the rows, making a multiplication table |
| [places-in-a-task](places-in-a-task.kav) | places | positive | a spawned task changes its own copy of a tensor: the caller's tensor stays as it was |
| [mix-match-and-if](mix-match-and-if.kav) | mix | positive | each order sets its cell by a match on its status, skipping orders an if rules out |
| [edges-only-number-and-largest](edges-only-number-and-largest.kav) | edges | positive | the only number of a one-number tensor is set, by #1 too, to Int's largest value |
| [misuse-const-tensor](misuse-const-tensor.kav) | misuse | negative | a number of a const tensor can't be changed: the tensor must be a let |
| [misuse-wrong-item-type](misuse-wrong-item-type.kav) | misuse | negative | a Float can't be put into a tensor of whole numbers |
| [fails-place-out-of-range](fails-place-out-of-range.kav) | fails | failure | setting a number at a place past the end, worked out while running, breaks the contract: a panic |
| [recipes-brighten-an-image](../clamp/recipes-brighten-an-image.kav) | recipes | positive | brighten an 8-bit image, with `std.tensor.Tensor.clamp` |
| [recipes-fill-a-heat-map](../zeros/recipes-fill-a-heat-map.kav) | recipes | positive | fill a heat map's grid, with `std.tensor.zeros` |
| n/a | stages | | its `require`s read the tensor itself, which is never a known value (1.8 names literals and constants of them), so they are checked only while running: see the fails row; every stage gives the same result |
