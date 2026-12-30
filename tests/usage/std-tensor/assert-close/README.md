# std.tensor.assert_close

`tensor.assert_close(a, b, rel:, abs:, ulps:) ! NotClose`: fails unless the shapes match and each number is close. Spec [14.33](../../../../docs/spec/14-standard-library/33-tensor/README.md).

Experimental (spec [12.8](../../../../docs/spec/12-maintainability.md#128-stable-and-experimental-features)): it is covered in every category, as a stable item is, and its cases are rewritten when it changes ([format.md](../../format.md)).

| Case | Category | Check | About |
|---|---|---|---|
| [basic-after-rounding](basic-after-rounding.kav) | basic | positive | tensors close enough |
| [forms-with-tolerances](forms-with-tolerances.kav) | forms | positive | assert_close takes the defaults of close, or a share, a gap or steps apart, each named |
| n/a | layout | | made by the tool from the other cases (format.md); no line break changes what the call means |
| [inputs-from-a-function](inputs-from-a-function.kav) | inputs | positive | assert_close compares a tensor a function worked out with the one it should give |
| [types-float32](types-float32.kav) | types | positive | for Float32 tensors the defaults are Float32's: a share of 1e-5, so 0.1 times 3 is close to 0.3 |
| n/a | nest | | it gives no value, only nothing or a `NotClose`: there is nothing to put inside another expression |
| n/a | chain | | it gives no value, only nothing or a `NotClose`: there is nothing to call next |
| [places-test-block](places-test-block.kav) | places | positive | in a test block, try turns a NotClose into the test's failure; close tensors pass |
| [mix-loop-catch](mix-loop-catch.kav) | mix | positive | for each pair in a loop, catch turns a NotClose into a message; only the pair that differs is reported |
| [edges-zeros-empty-and-nan](edges-zeros-empty-and-nan.kav) | edges | positive | 0.0 and -0.0 are close, two empty tensors are close, and NaN is close to nothing, not even NaN |
| [misuse-not-handled](misuse-not-handled.kav) | misuse | negative | assert_close can fail with NotClose, so its call needs try, catch or match |
| [fails-other-shapes](fails-other-shapes.kav) | fails | failure | tensors of two shapes are never close: assert_close fails with NotClose, an error value, not a panic |
| [recipes-a-small-quantized-layer](../quantized-matmul/recipes-a-small-quantized-layer.kav) | recipes | positive | a small quantized layer, with `std.tensor.Quantized.matmul` |
| [stages-negative-ulps](stages-negative-ulps.kav) | stages | negative | an ulps below 0 written out always breaks require ulps >= 0: a compile error |
| [stages-negative-ulps-worked-out](stages-negative-ulps-worked-out.kav) | stages | failure | the same ulps below 0, worked out while running, breaks the contract: a panic, not a NotClose |
