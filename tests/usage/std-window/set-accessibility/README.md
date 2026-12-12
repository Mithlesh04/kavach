# std.window.set_accessibility

`win.set_accessibility(tree: [AccessNode])` tells screen readers what is in a window the program draws itself: a tree of nodes, the first its root. An `AccessNode` has an `id`, a `role` (`AccessRole`), and a `name`, `value`, `states` (`[AccessState]`), `children` (ids) and `bounds` with defaults. A broken tree, or two `Focused` nodes, is a panic. It needs `Window`. Spec [14.22.8](../../../../docs/spec/14-standard-library/22-window/08-accessibility.md).

| Case | Category | Check | About |
|---|---|---|---|
| [basic-a-form-read-in-order](basic-a-form-read-in-order.kav) | basic | positive | a dialog's field, check box and button, read back |
| [conformance: window-access-tree-is-kept](../../../conformance/14-standard-library/window-access-tree-is-kept.kav) | basic | conformance | the tree kept, changed and read back: already a conformance test, linked, not copied |
| [conformance: window-access-node-defaults](../../../conformance/14-standard-library/window-access-node-defaults.kav) | basic | conformance | a node's defaults |
| [conformance: window-access-broken-tree-panics](../../../conformance/14-standard-library/window-access-broken-tree-panics.kav) | fails | conformance | a child not in the tree |
| [conformance: window-access-two-focused-panics](../../../conformance/14-standard-library/window-access-two-focused-panics.kav) | fails | conformance | two `Focused` nodes |
| [conformance: window-access-needs-window](../../../conformance/14-standard-library/window-access-needs-window.kav) | misuse | conformance | without `uses Window` |
| n/a | forms, layout, inputs, types, nest, chain, places, mix, edges, misuse, fails, recipes, stages | | `std.window` is experimental (spec [12.8](../../../../docs/spec/12-maintainability.md#128-stable-and-experimental-features)): `basic` cases only until it is stable |
