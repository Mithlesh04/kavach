# std.gpu.screen

`gpu.screen(win, present: Present.Vsync) -> Screen ! GpuError` draws into the window `win`. `present` says how frames are shown: `Vsync`, the default, waits for the screen's refresh; `Mailbox` and `Immediate` don't, and fall back to `Vsync` with no error where the GPU lacks them. Under `kavach test`, a screen on a fake window takes any mode and draws nowhere. It needs `Window`. Spec [14.24](../../../../docs/spec/14-standard-library/24-gpu.md), [14.24.2](../../../../docs/spec/14-standard-library/24-gpu.md#14242-present-modes).

| Case | Category | Check | About |
|---|---|---|---|
| [basic-mailbox-on-a-fake-window](basic-mailbox-on-a-fake-window.kav) | basic | positive | the spec's `Present.Mailbox`, one frame on the fake window |
| [conformance: gpu-fake-screen-takes-any-present-mode](../../../conformance/14-standard-library/gpu-fake-screen-takes-any-present-mode.kav) | basic | conformance | every mode on a fake window: already a conformance test, linked, not copied |
| [forms-each-present-mode](forms-each-present-mode.kav) | forms | positive | each present mode |
| n/a | layout | | made by the tool from the other cases (format.md); no line break changes what it means |
| [inputs-latency-worked-out](inputs-latency-worked-out.kav) | inputs | positive | latency worked out |
| [types-format-and-hdr](types-format-and-hdr.kav) | types | positive | format and hdr |
| [nest-format-length](nest-format-length.kav) | nest | positive | format length |
| n/a | chain | | a screen's one call is `frame()`, whose frame is drawn and shown, as basic and mix show |
| [places-in-a-function](places-in-a-function.kav) | places | positive | in a function |
| [mix-a-loop-of-frames](mix-a-loop-of-frames.kav) | mix | positive | a loop of frames |
| [edges-latency-1-and-3](edges-latency-1-and-3.kav) | edges | positive | latency 1 and 3 |
| [conformance: gpu-present-mode-is-a-present](../../../conformance/14-standard-library/gpu-present-mode-is-a-present.kav) | misuse | conformance | a `Bool` for the mode: already a conformance test, linked, not copied |
| [conformance: gpu-screen-needs-window](../../../conformance/15-gpu/gpu-screen-needs-window.kav) | misuse | conformance | already a conformance test, linked, not copied |
| [misuse-present-as-text](misuse-present-as-text.kav) | misuse | negative | present as text |
| n/a | fails | | its contract failures (a latency or samples out of range, a window given pixels) need a real window: a fake window takes any latency (14.24.2), and no case opens a real window on the host |
| [recipes-a-game-loop-that-falls-back](recipes-a-game-loop-that-falls-back.kav) | recipes | positive | a game loop that falls back |
| n/a | stages | | it needs `Window`: cases run it under `kavach test` with a fake window (11.5); `check` refuses a wrong argument type (misuse) |
