# std.app.save_file

`app.save_file(title, name, filters: [Filter] = []) -> String?` shows the system's save dialog, starting from the file name `name`, and gives where the person chose to save, or `none`. A `Filter(name:, extensions:)` lists a kind of file. It needs `Window`; writing the file still needs `Fs`. Under `kavach test` with the fake window, the person cancels. Spec [14.30](../../../../docs/spec/14-standard-library/30-app.md).

`std.app` is experimental (spec 12.8): its items get `basic` cases only until it is stable.

| Case | Category | Check | About |
|---|---|---|---|
| [basic-fake-person-cancels](basic-fake-person-cancels.kav) | basic | positive | `none`, with a name and a filter |
| n/a | forms, layout, inputs, types, nest, chain, places, mix, edges, misuse, fails, recipes, stages | | experimental (spec 12.8): basic cases only until it is stable |

Already in the conformance tests: dialogs need `Window`, a dialog may give `none`, filters ([tests/conformance/14-standard-library](../../../conformance/14-standard-library/README.md)).
