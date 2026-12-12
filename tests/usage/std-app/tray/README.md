# std.app.tray

`app.tray(icon: Image, tooltip: String) -> Tray ! AppError` shows `icon` in the system's tray until the `Tray` drops; `tray.events(send)` puts each click on it, a `TrayEvent` (`Clicked`, `DoubleClicked` or `RightClicked`), into the sending end of a channel. An icon is at most 256 by 256 pixels. It needs `Window`. Linux and macOS fail with `Unavailable` for now. Under `kavach test` nothing is shown, and `with Window = fake(tray: [...])` scripts the clicks. Spec [14.30](../../../../docs/spec/14-standard-library/30-app.md).

| Case | Category | Check | About |
|---|---|---|---|
| [basic-double-click-opens-the-inbox](basic-double-click-opens-the-inbox.kav) | basic | positive | scripted clicks answered in order |
| [conformance: app-tray-clicks-come-in-the-order-scripted](../../../conformance/14-standard-library/app-tray-clicks-come-in-the-order-scripted.kav) | basic | conformance | the first tray hears the script, a second nothing: already a conformance test, linked, not copied |
| [conformance: app-tray-icons-are-at-most-256-pixels](../../../conformance/14-standard-library/app-tray-icons-are-at-most-256-pixels.kav) | edges | conformance | 256 pixels a side, and one past |
| [conformance: app-tray-needs-window](../../../conformance/14-standard-library/app-tray-needs-window.kav) | misuse | conformance | without `uses Window` |
| [conformance: app-tray-fake-takes-tray-events](../../../conformance/14-standard-library/app-tray-fake-takes-tray-events.kav) | misuse | conformance | a window's event in `tray:` |
| n/a | forms, layout, inputs, types, nest, chain, places, mix, edges, misuse, fails, recipes, stages | | `std.app` is experimental (spec [12.8](../../../../docs/spec/12-maintainability.md#128-stable-and-experimental-features)): `basic` cases only until it is stable |
