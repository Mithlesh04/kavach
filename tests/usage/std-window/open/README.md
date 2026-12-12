# std.window.open

`window.open(title, width, height, resizable:, position:, min_size:, max_size:, always_on_top:, decorated:, transparent:, …) -> AppWindow ! WindowError` opens a window of `width` × `height` pixels, shown at once; it needs `Window`. On a machine with no screen it fails with `Unavailable`. Under `kavach test` with `with Window = fake`, the window lives in memory, at scale 1, and gets no events. Spec [14.22](../../../../docs/spec/14-standard-library/22-window/README.md), [14.22.3](../../../../docs/spec/14-standard-library/22-window/03-windows-for-applications.md), [11.5](../../../../docs/spec/11-testing/05-capabilities-are-faked.md).

These cases run only against the fake window, so nothing is shown on the machine.

| Case | Category | Check | About |
|---|---|---|---|
| [basic-fake-window-has-its-size](basic-fake-window-has-its-size.kav) | basic | positive | the size asked, scale 1, no events |
| [basic-owned-window-closes-with-its-owner](basic-owned-window-closes-with-its-owner.kav) | basic | positive | a dialog with `owner:` closes with its owner |
| [inputs-named-settings](inputs-named-settings.kav) | inputs | positive | named settings after the size |
| [chain-open-then-number](chain-open-then-number.kav) | chain | positive | two windows, two numbers |
| [misuse-size-is-whole-pixels](misuse-size-is-whole-pixels.kav) | misuse | negative | a `Float` width |
| n/a | nest, edges | | a real window, or `Unavailable` on a machine with no screen, depends on the machine |
| n/a | forms, layout, types, places, mix, fails, recipes, stages | | experimental (spec 12.8): basic cases only until it is stable |
