# std.gpu.canvas

`gpu.canvas(width, height) -> Canvas ! GpuError` is a picture drawn off the screen: `canvas.frame()` gives frames drawn as a window's are, and `canvas.pixels()` reads back what the last frame shown drew, four `UInt8`s a pixel. It needs `Window`, though it opens none. Spec [14.24.1](../../../../docs/spec/14-standard-library/24-gpu.md#14241-drawing-for-user-interfaces), [14.24.3](../../../../docs/spec/14-standard-library/24-gpu.md#14243-drawing-without-a-usable-gpu), [14.24](../../../../docs/spec/14-standard-library/24-gpu.md).

| Case | Category | Check | About |
|---|---|---|---|
| [basic-clear-and-read-back](basic-clear-and-read-back.kav) | basic | positive | clear to green, read the first pixel and the length |
| [basic-on-the-software-gpu](basic-on-the-software-gpu.kav) | basic | positive | `KAVACH_GPU=software` on Windows: WARP draws the canvas (14.24.3) |
| [fails-colour-past-one](fails-colour-past-one.kav) | fails | failure | a colour part of 1.5 |
| [misuse-needs-window](misuse-needs-window.kav) | misuse | negative | a `pub` function without `uses Window` |
| n/a | inputs, nest, chain, edges | | drawing with pipelines: in the conformance tests (clip, mask, samples, blending) |
| n/a | forms, layout, types, places, mix, recipes, stages | | experimental (spec 12.8): basic cases only until it is stable |
