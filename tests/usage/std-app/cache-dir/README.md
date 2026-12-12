# std.app.cache_dir

`app.cache_dir(name) -> String ! AppError` gives the folder where the program called `name` keeps what it can make again, which the system may clear, made with its parents if missing: `%LOCALAPPDATA%\name\cache` on Windows, `$XDG_CACHE_HOME/name` or `~/.cache/name` on Linux, `~/Library/Caches/name` on macOS. It needs `Fs.write`. Spec [14.30](../../../../docs/spec/14-standard-library/30-app.md).

`std.app` is experimental (spec 12.8): its items get `basic` cases only until it is stable. The case makes a folder, so it runs only in a throwaway Linux container (`Needs: files`, `Only: linux`), with `XDG_CACHE_HOME` set by `Env:`.

| Case | Category | Check | About |
|---|---|---|---|
| [basic-follows-xdg-cache-home](basic-follows-xdg-cache-home.kav) | basic | positive | the folder under `XDG_CACHE_HOME`, and it exists |
| n/a | forms, layout, inputs, types, nest, chain, places, mix, edges, misuse, fails, recipes, stages | | experimental (spec 12.8): basic cases only until it is stable |

Already in the conformance tests: the fake folders under test, `Fs.write` needed for folders ([tests/conformance/14-standard-library](../../../conformance/14-standard-library/README.md)).
