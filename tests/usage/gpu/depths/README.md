# std.gpu.Canvas.depths

`canvas.depths() -> Texture` gives a canvas's depths (15.3) as a texture a fragment fn compares with, `sample_compare`, as a shadow map is read. It changes as the canvas is drawn into, and its depths are 1, the farthest, until a frame draws them. Only the GPU reads it. A canvas of 4 samples a pixel has none to give: a panic (a contract). A draw into the canvas that reads its own depths is a panic. Spec [14.24.1](../../../../docs/spec/14-standard-library/24-gpu.md#14241-drawing-for-user-interfaces), [15.3](../../../../docs/spec/15-gpu/03-drawing.md#shadow-maps).

| Case | Category | Check | About |
|---|---|---|---|
| [basic-depths-change-as-the-canvas-is-drawn](basic-depths-change-as-the-canvas-is-drawn.kav) | basic | positive | one texture of depths, read before and after a draw |
| [conformance: gpu-shadow-map-darkens-what-is-behind](../../../conformance/15-gpu/gpu-shadow-map-darkens-what-is-behind.kav) | basic | conformance | a shadow map, and depths of 1 before any draw: already a conformance test, linked, not copied |
| [conformance: gpu-canvas-depths-need-one-sample](../../../conformance/14-standard-library/gpu-canvas-depths-need-one-sample.kav) | fails | conformance | a canvas of 4 samples |
| [conformance: gpu-a-canvas-cant-read-its-depths](../../../conformance/14-standard-library/gpu-a-canvas-cant-read-its-depths.kav) | fails | conformance | a draw reading its own canvas's depths |
| n/a | forms, layout, inputs, types, nest, chain, places, mix, edges, misuse, fails, recipes, stages | | drawing is experimental (spec [12.8](../../../../docs/spec/12-maintainability.md#128-stable-and-experimental-features)): `basic` cases only until it is stable |
