# std.gpu.screen

`gpu.screen(win, present: Present.Vsync) -> Screen ! GpuError` draws into the window `win`. `present` says how frames are shown: `Vsync`, the default, waits for the screen's refresh; `Mailbox` and `Immediate` don't, and fall back to `Vsync` with no error where the GPU lacks them. Under `kavach test`, a screen on a fake window takes any mode and draws nowhere. It needs `Window`. Spec [14.24](../../../../docs/spec/14-standard-library/24-gpu.md), [14.24.2](../../../../docs/spec/14-standard-library/24-gpu.md#14242-present-modes).

| Case | Category | Check | About |
|---|---|---|---|
| [basic-mailbox-on-a-fake-window](basic-mailbox-on-a-fake-window.kav) | basic | positive | the spec's `Present.Mailbox`, one frame on the fake window |
| [conformance: gpu-fake-screen-takes-any-present-mode](../../../conformance/14-standard-library/gpu-fake-screen-takes-any-present-mode.kav) | basic | conformance | every mode on a fake window: already a conformance test, linked, not copied |
| [conformance: gpu-present-mode-is-a-present](../../../conformance/14-standard-library/gpu-present-mode-is-a-present.kav) | misuse | conformance | a `Bool` for the mode: already a conformance test, linked, not copied |
| [conformance: gpu-screen-needs-window](../../../conformance/15-gpu/gpu-screen-needs-window.kav) | misuse | conformance | already a conformance test, linked, not copied |
| n/a | forms, inputs, nest, chain, edges, misuse, fails, stages | | drawing is experimental (spec [12.8](../../../../docs/spec/12-maintainability.md#128-stable-and-experimental-features)): `basic` cases only until it is stable |
| n/a | layout, types, places, mix, recipes | | experimental (spec 12.8): basic cases only until it is stable |
