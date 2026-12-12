# std.clipboard.read_text

`clipboard.read_text() -> String ! ClipboardError` gives the clipboard's text; it fails with `Empty` when the clipboard holds none, and `Unavailable(reason)` on a machine with no clipboard. It needs `Clipboard`. These cases use the fake clipboard of `kavach test` only. Spec [14.17](../../../../docs/spec/14-standard-library/17-clipboard.md).

| Case | Category | Check | About |
|---|---|---|---|
| [basic-reads-the-copied-text](basic-reads-the-copied-text.kav) | basic | positive | the text copied first is pasted |
| [nest-as-an-argument](nest-as-an-argument.kav) | nest | positive | passed straight to another function |
| [mix-picture-replaces-text](mix-picture-replaces-text.kav) | mix | positive | no text after a picture is written |
| [mix-pasted-quantities-into-a-dict](mix-pasted-quantities-into-a-dict.kav) | mix | positive | each paste of a `for` loop read as a quantity with `catch`, added to a dict by a `match` with a guard |
| [misuse-can-fail](misuse-can-fail.kav) | misuse | negative | the result without `try` |
| [fails-empty-at-first](fails-empty-at-first.kav) | fails | positive | `Empty` matched by name |
| [recipes-paste-a-quantity](recipes-paste-a-quantity.kav) | recipes | positive | a pasted number, or 1 |
| [conformance: clipboard-error-is-empty-or-unavailable](../../../conformance/14-standard-library/clipboard-error-is-empty-or-unavailable.kav) | fails | conformance | the error's two variants |
| [conformance: clipboard-fake-starts-empty](../../../conformance/11-testing/clipboard-fake-starts-empty.kav) | edges | conformance | the fake starts empty |
| [conformance: clipboard-needs-the-clipboard-capability](../../../conformance/14-standard-library/clipboard-needs-the-clipboard-capability.kav) | misuse | conformance | `Clipboard` must be listed |
| n/a | forms, inputs, types | | it takes no arguments and gives only a `String` |
| n/a | layout | | made by the tool from the other cases |
| n/a | chain | | in [write-text/chain-read-then-trim](../write-text/chain-read-then-trim.kav) |
| n/a | places | | the same rule as [write-text/places-in-a-method](../write-text/places-in-a-method.kav): any function or method that lists `Clipboard` |
| [stages-test-needs-clipboard.cases.toml](../stages-test-needs-clipboard.cases.toml), row `std.clipboard.read_text` | stages | negative | a `test` block without `uses Clipboard` is refused at check |
