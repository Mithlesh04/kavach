# std.gpu.Frame.clear_clip

`frame.clear_clip()`: from now on, draws change any pixel again. A new frame starts with no clip. It needs `Window`. The case draws into a canvas and reads its pixels back, so it says `Needs: gpu`; the colours it prints are 0 and 255, which every GPU gives exactly. Spec [14.24.1](../../../../docs/spec/14-standard-library/24-gpu.md#14241-drawing-for-user-interfaces).

| Case | Category | Check | About |
|---|---|---|---|
| [basic-whole-frame-again](basic-whole-frame-again.kav) | basic | positive | a clip set, then lifted: the square covers all |
| n/a | forms, inputs, nest, chain, edges, misuse, fails, stages | | drawing is experimental (spec [12.8](../../../../docs/spec/12-maintainability.md#128-stable-and-experimental-features)): `basic` cases only until it is stable |
| n/a | layout, types, places, mix, recipes | | experimental (spec 12.8): basic cases only until it is stable |
