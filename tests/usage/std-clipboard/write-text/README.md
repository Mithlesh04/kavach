# std.clipboard.write_text

`clipboard.write_text(text) ! ClipboardError` puts `text` on the clipboard, in place of what was there. It needs `Clipboard`. Under `kavach test` the clipboard is a fake in memory that starts empty, so these cases never read or change the machine's clipboard. Spec [14.17](../../../../docs/spec/14-standard-library/17-clipboard.md).

| Case | Category | Check | About |
|---|---|---|---|
| [basic-written-then-read](basic-written-then-read.kav) | basic | positive | written, then read back |
| [forms-named-argument](forms-named-argument.kav) | forms | positive | the text passed as `text:` |
| [inputs-replaces-and-unicode](inputs-replaces-and-unicode.kav) | inputs | positive | a template, then Unicode text that replaces it |
| [chain-read-then-trim](chain-read-then-trim.kav) | chain | positive | read back, trimmed and upper-cased |
| [places-in-a-method](places-in-a-method.kav) | places | positive | in a method that lists `Clipboard` |
| [edges-long-text](edges-long-text.kav) | edges | positive | 100,000 characters kept whole |
| [misuse-takes-text](misuse-takes-text.kav) | misuse | negative | an `Int` |
| [recipes-copy-an-order-summary](recipes-copy-an-order-summary.kav) | recipes | positive | an order's lines copied, one per line |
| n/a | layout | | made by the tool from the other cases |
| n/a | types | | it takes only a `String`; an `Int` is the misuse case |
| n/a | nest | | it gives no value to use inside an expression |
| n/a | mix | | with pictures: [read-text/mix-picture-replaces-text](../read-text/mix-picture-replaces-text.kav) and [write-image/mix-text-replaces-picture](../write-image/mix-text-replaces-picture.kav) |
| n/a | fails | | the fake clipboard never fails to take text; `Unavailable` needs a machine with no clipboard |
| n/a | edges: empty text | | the spec doesn't say whether `read_text` gives `""` or fails with `Empty` after `write_text("")`: an open question |
| [stages-native-test-not-run](stages-native-test-not-run.kav) | stages | positive | A test that reaches C runs in native code, which has no Clipboard fake yet: a test that uses the clipboard is listed as not run there, and doesn't fail kavach test. |
| [stages-test-needs-clipboard.cases.toml](../stages-test-needs-clipboard.cases.toml), row `std.clipboard.write_text` | stages | negative | a `test` block without `uses Clipboard` is refused at check |
