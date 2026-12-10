# std.gpu.GpuError.Lost

`GpuError.Lost(reason: String)` says the GPU was lost while the program drew: its driver was reset, it was unplugged, or the system moved the program to another GPU. `frame()` of a screen or canvas made on the lost GPU gives it, at once and every time after. The program makes its screens, canvases and textures again, on the GPU opened again; pipelines need nothing. `KAVACH_FAKE_GPU_LOSS=n` loses the GPU as the program asks for its `n`th frame, counting the frames of every screen and canvas from 1. Spec [14.24.6](../../../../docs/spec/14-standard-library/24-gpu.md#14246-a-lost-gpu).

| Case | Category | Check | About |
|---|---|---|---|
| [basic-a-canvas-made-again](basic-a-canvas-made-again.kav) | basic | positive | a loss at the second frame, the canvas made again |
| [conformance: gpu-a-lost-gpu-is-an-error-to-handle](../../../conformance/14-standard-library/gpu-a-lost-gpu-is-an-error-to-handle.kav) | basic | conformance | frames as usual with no loss: already a conformance test, linked, not copied |
| [forms-caught-or-matched](forms-caught-or-matched.kav) | forms | positive | caught or matched |
| n/a | layout | | made by the tool from the other cases (format.md); no line break changes what it means |
| n/a | inputs | | it is a value the runtime gives when the GPU is lost, not something called |
| n/a | types | | its one field, `reason`, is text the spec doesn't fix |
| n/a | nest | | it is matched or caught, never used inside an expression |
| n/a | chain | | it is matched or caught, never used inside an expression |
| [places-in-a-function-that-fails](places-in-a-function-that-fails.kav) | places | positive | in a function that fails |
| n/a | mix | | the basic case and recipes-a-viewer-recovers match it in a `for` loop of frames |
| [edges-a-loss-that-never-comes](edges-a-loss-that-never-comes.kav) | edges | positive | a loss that never comes |
| n/a | misuse | | it is a variant the runtime gives: there is no wrong way to call it; a `match` that misses a variant is `match`'s own misuse |
| [fails-a-texture-made-before-the-loss](fails-a-texture-made-before-the-loss.kav) | fails | failure | a texture made before the loss |
| [fails-pixels-of-a-lost-canvas](fails-pixels-of-a-lost-canvas.kav) | fails | failure | pixels of a lost canvas |
| [recipes-a-viewer-recovers](recipes-a-viewer-recovers.kav) | recipes | positive | a viewer recovers |
| n/a | stages | | a loss happens only while running: `KAVACH_FAKE_GPU_LOSS` loses the GPU at a frame (14.24.6) |
