# std.clipboard.write_html

`clipboard.write_html(html, text) ! ClipboardError` puts `html` on the clipboard, with `text` for programs that paste only text, in place of what was there; `read_text` gives the text twin. Empty HTML reads back as `none`. It needs `Clipboard`. Under `kavach test` the clipboard is a fake in memory that starts empty, so these cases never read or change the machine's clipboard. Spec [14.17](../../../../docs/spec/14-standard-library/17-clipboard.md).

| Case | Category | Check | About |
|---|---|---|---|
| [basic-written-then-read](basic-written-then-read.kav) | basic | positive | written, then read back as HTML |
| [forms-named-arguments](forms-named-arguments.kav) | forms | positive | `html:` and `text:` by name |
| [inputs-text-twin-is-the-text](inputs-text-twin-is-the-text.kav) | inputs | positive | templates; `read_text` gives the twin |
| [places-in-a-method](places-in-a-method.kav) | places | positive | in a record's method that lists `Clipboard` |
| [mix-text-replaces-html](mix-text-replaces-html.kav) | mix | positive | text written after HTML leaves no HTML |
| [mix-a-match-on-an-optional-score](mix-a-match-on-an-optional-score.kav) | mix | positive | a `match` with a guard on an optional score picks the HTML and its text, for each entry of a dict |
| [edges-empty-html-reads-none](edges-empty-html-reads-none.kav) | edges | positive | `""` reads as `none`, the twin stays |
| [edges-unicode-kept](edges-unicode-kept.kav) | edges | positive | Japanese, Greek and an emoji |
| [misuse-needs-the-text-twin](misuse-needs-the-text-twin.kav) | misuse | negative | the twin left out |
| [recipes-copy-a-price-table](recipes-copy-a-price-table.kav) | recipes | positive | an HTML table with tab-separated lines |
| [stages-test-needs-clipboard.cases.toml](../stages-test-needs-clipboard.cases.toml), row `std.clipboard.write_html` | stages | negative | a `test` block without `uses Clipboard` is refused at check |
| [conformance: clipboard-fake-holds-html](../../../conformance/11-testing/clipboard-fake-holds-html.kav) | basic | conformance | the fake holds HTML in generated tests: already a conformance test, linked, not copied |
| n/a | layout | | made by the tool from the other cases |
| n/a | types | | it takes only two `String`s |
| n/a | nest, chain | | it gives no value; reading it back is in [read-html](../read-html/README.md) |
| n/a | fails | | the fake clipboard never fails to take HTML; `Unavailable` needs a machine with no clipboard |
