# std.gpu.GpuError.Lost

`GpuError.Lost(reason: String)` says the GPU was lost while the program drew: its driver was reset, it was unplugged, or the system moved the program to another GPU. `frame()` of a screen or canvas made on the lost GPU gives it, at once and every time after. The program makes its screens, canvases and textures again, on the GPU opened again; pipelines need nothing. `KAVACH_FAKE_GPU_LOSS=n` loses the GPU as the program asks for its `n`th frame, counting the frames of every screen and canvas from 1. Spec [14.24.6](../../../../docs/spec/14-standard-library/24-gpu.md#14246-a-lost-gpu).

| Case | Category | Check | About |
|---|---|---|---|
| [basic-a-canvas-made-again](basic-a-canvas-made-again.kav) | basic | positive | a loss at the second frame, the canvas made again |
| [conformance: gpu-a-lost-gpu-is-an-error-to-handle](../../../conformance/14-standard-library/gpu-a-lost-gpu-is-an-error-to-handle.kav) | basic | conformance | frames as usual with no loss: already a conformance test, linked, not copied |
| n/a | forms, layout, inputs, types, nest, chain, places, mix, edges, misuse, fails, recipes, stages | | drawing is experimental (spec [12.8](../../../../docs/spec/12-maintainability.md#128-stable-and-experimental-features)): `basic` cases only until it is stable |
