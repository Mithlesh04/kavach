# std.gpu.Frame.set_mask

`frame.set_mask(mask)`: from now on, draws use the frame's mask: `Mask.Off`, not at all (at first); `Mask.Write`, a draw marks the pixels where its fragment fn gives an opacity above 0, and colours none; `Mask.Inside`, it draws only on marked pixels; `Mask.Outside`, only on others. It needs `Window`. The case draws into a canvas and reads its pixels back, so it says `Needs: gpu`; the colours it prints are 0 and 255, which every GPU gives exactly. Spec [14.24.1](../../../../docs/spec/14-standard-library/24-gpu.md#14241-drawing-for-user-interfaces).

| Case | Category | Check | About |
|---|---|---|---|
| [basic-draw-inside-a-shape](basic-draw-inside-a-shape.kav) | basic | positive | the left half marked, then drawn inside |
| [conformance: gpu-mask-limits-draws](../../../conformance/14-standard-library/gpu-mask-limits-draws.kav) | basic | conformance | `Inside` and `Outside`: already a conformance test, linked, not copied |
| n/a | forms, inputs, nest, chain, edges, misuse, fails, stages | | drawing is experimental (spec [12.8](../../../../docs/spec/12-maintainability.md#128-stable-and-experimental-features)): `basic` cases only until it is stable |
| n/a | layout, types, places, mix, recipes | | experimental (spec 12.8): basic cases only until it is stable |
