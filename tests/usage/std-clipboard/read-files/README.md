# std.clipboard.read_files

`clipboard.read_files() -> [String]? ! ClipboardError` gives the full paths of the files copied, as a file manager copies them, in the order they were copied; `none` when it holds none, and an empty list reads as `none`. It needs `Clipboard`. Under `kavach test` the fake clipboard never holds files, as nothing in Kavach writes them, so every case here sees `none`. Spec [14.17](../../../../docs/spec/14-standard-library/17-clipboard.md).

| Case | Category | Check | About |
|---|---|---|---|
| [basic-fake-holds-no-files](basic-fake-holds-no-files.kav) | basic | positive | `none` on the fake |
| [nest-count-with-a-default](nest-count-with-a-default.kav) | nest | positive | `?? []` counted inside a comparison |
| [chain-names-of-the-files](chain-names-of-the-files.kav) | chain | positive | `?? []`, `map`, `join` |
| [edges-text-and-html-are-no-files](edges-text-and-html-are-no-files.kav) | edges | positive | a path copied as text, and HTML, are no files |
| [misuse-optional-list-in-a-loop](misuse-optional-list-in-a-loop.kav) | misuse | negative | a `[String]?` looped over |
| [misuse-can-fail](misuse-can-fail.kav) | misuse | negative | the result without `try` |
| [recipes-paste-files-or-a-path](recipes-paste-files-or-a-path.kav) | recipes | positive | files, else a path copied as text |
| [stages-test-needs-clipboard.cases.toml](../stages-test-needs-clipboard.cases.toml), row `std.clipboard.read_files` | stages | negative | a `test` block without `uses Clipboard` is refused at check |
| [conformance: clipboard-files-need-the-capability](../../../conformance/14-standard-library/clipboard-files-need-the-capability.kav) | misuse | conformance | `Clipboard` must be listed: already a conformance test, linked, not copied |
| n/a | forms, inputs, types | | it takes no arguments and gives only a `[String]?` |
| n/a | layout | | made by the tool from the other cases |
| n/a | places | | the same rule as [write-html/places-in-a-method](../write-html/places-in-a-method.kav) |
| [mix-a-union-of-what-to-paste](mix-a-union-of-what-to-paste.kav) | mix | positive | its optional picks a union variant with `if let`, matched with a guard on the payload |
| n/a | fails | | no files gives `none`, not an error; `Unavailable` needs a machine with no clipboard |
