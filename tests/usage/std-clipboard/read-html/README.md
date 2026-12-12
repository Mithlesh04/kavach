# std.clipboard.read_html

`clipboard.read_html() -> String? ! ClipboardError` gives the clipboard's HTML, or `none` when it holds none: empty, text only, or a picture. Windows and Linux give back what was written; macOS wraps it in a whole document. It needs `Clipboard`. These cases use the fake clipboard of `kavach test` only. Spec [14.17](../../../../docs/spec/14-standard-library/17-clipboard.md).

| Case | Category | Check | About |
|---|---|---|---|
| [basic-reads-copied-html](basic-reads-copied-html.kav) | basic | positive | the HTML copied first is pasted |
| [nest-with-a-default](nest-with-a-default.kav) | nest | positive | with `??`, as another function's argument |
| [chain-contains-a-tag](chain-contains-a-tag.kav) | chain | positive | `?? ""`, then `contains` |
| [mix-picture-replaces-html](mix-picture-replaces-html.kav) | mix | positive | no HTML after a picture is written |
| [mix-kind-of-paste-in-a-loop](mix-kind-of-paste-in-a-loop.kav) | mix | positive | a `match` with a guard on its optional names each paste of a `for` loop |
| [edges-newest-html-wins](edges-newest-html-wins.kav) | edges | positive | two writes: the second is read |
| [misuse-optional-needs-a-value](misuse-optional-needs-a-value.kav) | misuse | negative | a `String?` used as a `String` |
| [misuse-can-fail](misuse-can-fail.kav) | misuse | negative | the result without `try` |
| [recipes-paste-rich-or-plain](recipes-paste-rich-or-plain.kav) | recipes | positive | HTML if there is some, else the text escaped |
| [stages-test-needs-clipboard.cases.toml](../stages-test-needs-clipboard.cases.toml), row `std.clipboard.read_html` | stages | negative | a `test` block without `uses Clipboard` is refused at check |
| [conformance: clipboard-without-html-or-files-reads-none](../../../conformance/14-standard-library/clipboard-without-html-or-files-reads-none.kav) | edges | conformance | `none` when empty or text only: already a conformance test, linked, not copied |
| n/a | forms, inputs, types | | it takes no arguments and gives only a `String?` |
| n/a | layout | | made by the tool from the other cases |
| n/a | places | | the same rule as [write-html/places-in-a-method](../write-html/places-in-a-method.kav): any function or method that lists `Clipboard` |
| n/a | fails | | a clipboard with no HTML gives `none`, not an error; `Unavailable` needs a machine with no clipboard |
