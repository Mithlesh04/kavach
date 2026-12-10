# std.gpu.Canvas.depths

`canvas.depths() -> Texture` gives a canvas's depths (15.3) as a texture a fragment fn compares with, `sample_compare`, as a shadow map is read. It changes as the canvas is drawn into, and its depths are 1, the farthest, until a frame draws them. Only the GPU reads it. A canvas of 4 samples a pixel has none to give: a panic (a contract). A draw into the canvas that reads its own depths is a panic. Spec [14.24.1](../../../../docs/spec/14-standard-library/24-gpu.md#14241-drawing-for-user-interfaces), [15.3](../../../../docs/spec/15-gpu/03-drawing.md#shadow-maps).

| Case | Category | Check | About |
|---|---|---|---|
| [basic-depths-change-as-the-canvas-is-drawn](basic-depths-change-as-the-canvas-is-drawn.kav) | basic | positive | one texture of depths, read before and after a draw |
| [conformance: gpu-shadow-map-darkens-what-is-behind](../../../conformance/15-gpu/gpu-shadow-map-darkens-what-is-behind.kav) | basic | conformance | a shadow map, and depths of 1 before any draw: already a conformance test, linked, not copied |
| n/a | forms | | one way to write it, with no arguments |
| n/a | layout | | made by the tool from the other cases (format.md); no line break changes what it means |
| n/a | inputs | | it takes no arguments |
| n/a | types | | it gives a `Texture` that only `sample_compare` reads (15.3) |
| n/a | nest | | the texture it gives is read by `sample_compare` in a fragment fn: sample-compare's cases use it so |
| n/a | chain | | the texture it gives is read by `sample_compare` in a fragment fn: sample-compare's cases use it so |
| n/a | places | | the texture it gives is read by `sample_compare` in a fragment fn: sample-compare's cases use it so |
| n/a | mix | | sample-compare's mix case reads it in a loop of depths |
| [edges-back-to-1-after-a-clear](edges-back-to-1-after-a-clear.kav) | edges | positive | back to 1 after a clear |
| [misuse-an-argument](misuse-an-argument.kav) | misuse | negative | an argument |
| [conformance: gpu-canvas-depths-need-one-sample](../../../conformance/14-standard-library/gpu-canvas-depths-need-one-sample.kav) | fails | conformance | a canvas of 4 samples |
| [conformance: gpu-a-canvas-cant-read-its-depths](../../../conformance/14-standard-library/gpu-a-canvas-cant-read-its-depths.kav) | fails | conformance | a draw reading its own canvas's depths |
| [fails-a-canvas-of-4-samples](fails-a-canvas-of-4-samples.kav) | fails | failure | a canvas of 4 samples |
| [fails-given-to-a-sample](fails-given-to-a-sample.kav) | fails | failure | given to a sample |
| [recipes-a-post-shadows-the-ground](../sample-compare/recipes-a-post-shadows-the-ground.kav) | recipes | positive | a post shadows the ground |
| n/a | stages | | drawing happens only while running: `check` refuses a wrong argument (misuse), and `kavach build` checks the shaders, where a refusal is Kavach's own bug, never the program's (14.24) |
