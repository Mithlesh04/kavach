# std.window.accessibility

`win.accessibility() -> [AccessNode]` gives the window's accessibility tree as it keeps it now: each node before its children, in the order of `children`, and only the nodes the root reaches. On a closed window, or before any tree, it is `[]`. It needs `Window`. Spec [14.22.8](../../../../docs/spec/14-standard-library/22-window/08-accessibility.md).

| Case | Category | Check | About |
|---|---|---|---|
| [basic-children-order-is-reading-order](basic-children-order-is-reading-order.kav) | basic | positive | a group before a button, as the root's `children` say |
| [conformance: window-access-tree-is-kept](../../../conformance/14-standard-library/window-access-tree-is-kept.kav) | basic | conformance | `[]` before a tree and after `close()`; unreached nodes left out: already a conformance test, linked, not copied |
| [conformance: window-access-tree-on-a-real-window](../../../conformance/14-standard-library/window-access-tree-on-a-real-window.kav) | basic | conformance | on a real window |
| n/a | forms, layout, inputs, types, nest, chain, places, mix, edges, misuse, fails, recipes, stages | | `std.window` is experimental (spec [12.8](../../../../docs/spec/12-maintainability.md#128-stable-and-experimental-features)): `basic` cases only until it is stable |
