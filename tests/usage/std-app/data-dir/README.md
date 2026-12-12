# std.app.data_dir

`app.data_dir(name) -> String ! AppError` gives the folder where the program called `name` keeps its data, made with its parents if missing: `%APPDATA%\name` on Windows, `$XDG_DATA_HOME/name` or `~/.local/share/name` on Linux, `~/Library/Application Support/name` on macOS. It needs `Fs.write`. Spec [14.30](../../../../docs/spec/14-standard-library/30-app.md).

`std.app` is experimental (spec 12.8): its items get `basic` cases only until it is stable; its `misuse` case was written before that rule. The `basic` case makes a folder, so it runs only in a throwaway Linux container (`Needs: files`, `Only: linux`), with `XDG_DATA_HOME` set by `Env:`.

| Case | Category | Check | About |
|---|---|---|---|
| [basic-follows-xdg-data-home](basic-follows-xdg-data-home.kav) | basic | positive | the folder under `XDG_DATA_HOME`, and it exists |
| [misuse-needs-fs-write](misuse-needs-fs-write.kav) | misuse | negative | a function with only `Fs.read` |
| n/a | forms, layout, inputs, types, nest, chain, places, mix, edges, fails, recipes, stages | | experimental (spec 12.8): basic cases only until it is stable |

Already in the conformance tests: the fake folders under test, `Fs.write` needed for folders and crash reports ([tests/conformance/14-standard-library](../../../conformance/14-standard-library/README.md)).
