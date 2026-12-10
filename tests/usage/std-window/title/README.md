# std.window.title

`win.title() -> String` gives the title `win.set_title(title)` last gave the window, or the one it opened with. It is kept by `std.window`, not read from the system, so it is the same under the fake window and after `close()`. Both need `Window`. Spec [14.22](../../../../docs/spec/14-standard-library/22-window/README.md).

| Case | Category | Check | About |
|---|---|---|---|
| [basic-reads-what-was-set](basic-reads-what-was-set.kav) | basic | positive | the opening title, then the one set |
| [edges-after-close-and-unicode](edges-after-close-and-unicode.kav) | edges | positive | an empty title, a Japanese and Cyrillic title, after `close()` |
| [nest-title-in-text](nest-title-in-text.kav) | nest | positive | in a template and a comparison |
| [misuse-set-title-takes-text](misuse-set-title-takes-text.kav) | misuse | negative | a number as the title |
| n/a | inputs, chain | | it takes no arguments, and gives `String`, covered by the `string` group |
| n/a | forms, layout, types, places, mix, fails, recipes, stages | | experimental (spec 12.8): basic cases only until it is stable |
