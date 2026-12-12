# std.gpu.Frame.set_premultiplied

`frame.set_premultiplied(on)`: from now on, draws blend their colours as premultiplied, the fragment fn's red, green and blue already multiplied by its opacity. Off at first: a colour is blended by its opacity. It needs `Window`. The case draws into a canvas and reads its pixels back, so it says `Needs: gpu`; the colours it prints are 0 and 255, which every GPU gives exactly. Spec [14.24.1](../../../../docs/spec/14-standard-library/24-gpu.md#14241-drawing-for-user-interfaces).

| Case | Category | Check | About |
|---|---|---|---|
| [basic-light-added-over-black](basic-light-added-over-black.kav) | basic | positive | white at opacity 0: 255 premultiplied, 0 by opacity |
| [conformance: gpu-premultiplied-blending](../../../conformance/14-standard-library/gpu-premultiplied-blending.kav) | basic | conformance | half-transparent red, both ways: already a conformance test, linked, not copied |
| n/a | forms, inputs, nest, chain, edges, misuse, fails, stages | | drawing is experimental (spec [12.8](../../../../docs/spec/12-maintainability.md#128-stable-and-experimental-features)): `basic` cases only until it is stable |
| n/a | layout, types, places, mix, recipes | | experimental (spec 12.8): basic cases only until it is stable |
