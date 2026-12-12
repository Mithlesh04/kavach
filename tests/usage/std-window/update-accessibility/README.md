# std.window.update_accessibility

`win.update_accessibility(nodes: [AccessNode])` changes a window's accessibility tree: each node given takes the place of the node with its `id`, whole, or is new. A node is taken away by giving its parent without it. Before `set_accessibility` it is a panic. It needs `Window`. Spec [14.22.8](../../../../docs/spec/14-standard-library/22-window/08-accessibility.md).

| Case | Category | Check | About |
|---|---|---|---|
| [basic-a-slider-moved-by-a-screen-reader](basic-a-slider-moved-by-a-screen-reader.kav) | basic | positive | a scripted `Increment` answered with the slider's new value |
| [conformance: window-access-tree-is-kept](../../../conformance/14-standard-library/window-access-tree-is-kept.kav) | basic | conformance | nodes added, replaced and left out, `Focused` moved: already a conformance test, linked, not copied |
| [conformance: window-access-update-before-set-panics](../../../conformance/14-standard-library/window-access-update-before-set-panics.kav) | fails | conformance | an update before any tree |
| n/a | forms, layout, inputs, types, nest, chain, places, mix, edges, misuse, fails, recipes, stages | | `std.window` is experimental (spec [12.8](../../../../docs/spec/12-maintainability.md#128-stable-and-experimental-features)): `basic` cases only until it is stable |
