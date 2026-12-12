# std.gpu.Frame.set_clip

`frame.set_clip(x, y, width, height)`: from now on, draws change only the pixels inside this rectangle, in pixels from the frame's top left. A rectangle past the frame's edges is cut to them; one of no pixels draws nothing; a negative number is a panic. It needs `Window`. The case draws into a canvas and reads its pixels back, so it says `Needs: gpu`; the colours it prints are 0 and 255, which every GPU gives exactly. Spec [14.24.1](../../../../docs/spec/14-standard-library/24-gpu.md#14241-drawing-for-user-interfaces).

| Case | Category | Check | About |
|---|---|---|---|
| [basic-right-half-only](basic-right-half-only.kav) | basic | positive | a square drawn into the right half only |
| [conformance: gpu-clip-keeps-draws-inside](../../../conformance/14-standard-library/gpu-clip-keeps-draws-inside.kav) | basic | conformance | inside and outside a clip, and `clear_clip`: already a conformance test, linked, not copied |
| n/a | forms, inputs, nest, chain, edges, misuse, fails, stages | | drawing is experimental (spec [12.8](../../../../docs/spec/12-maintainability.md#128-stable-and-experimental-features)): `basic` cases only until it is stable |
| n/a | layout, types, places, mix, recipes | | experimental (spec 12.8): basic cases only until it is stable |
