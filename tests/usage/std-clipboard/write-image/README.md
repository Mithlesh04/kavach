# std.clipboard.write_image

`clipboard.write_image(img) ! ClipboardError` puts the `std.image` picture `img` on the clipboard, in place of what was there; `clipboard.read_image() -> Image? ! ClipboardError` gives it back, or `none` when the clipboard holds no picture. Both need `Clipboard`. These cases use the fake clipboard of `kavach test` only. Spec [14.17](../../../../docs/spec/14-standard-library/17-clipboard.md).

| Case | Category | Check | About |
|---|---|---|---|
| [basic-picture-read-back](basic-picture-read-back.kav) | basic | positive | the same picture comes back |
| [forms-named-argument](forms-named-argument.kav) | forms | positive | the picture passed as `img:` |
| [mix-text-replaces-picture](mix-text-replaces-picture.kav) | mix | positive | `none` after text is written |
| [mix-a-swatch-picked-from-a-dict](mix-a-swatch-picked-from-a-dict.kav) | mix | positive | a swatch from a dict copied in a `for` loop with `if let`, its width read with `?.` and `??` |
| [edges-one-pixel](edges-one-pixel.kav) | edges | positive | the smallest picture, one pixel |
| [misuse-takes-an-image](misuse-takes-an-image.kav) | misuse | negative | a `[UInt8]` instead of an `Image` |
| [recipes-copy-a-colour-swatch](recipes-copy-a-colour-swatch.kav) | recipes | positive | a square of one colour made and copied |
| [conformance: clipboard-fake-holds-a-picture](../../../conformance/11-testing/clipboard-fake-holds-a-picture.kav) | basic | conformance | size and pixels come back |
| [conformance: clipboard-without-a-picture-reads-none](../../../conformance/14-standard-library/clipboard-without-a-picture-reads-none.kav) | edges | conformance | `read_image` gives `none` when empty or holding text |
| [conformance: clipboard-writing-needs-the-capability](../../../conformance/14-standard-library/clipboard-writing-needs-the-capability.kav) | misuse | conformance | `Clipboard` must be listed |
| n/a | layout | | made by the tool from the other cases |
| n/a | inputs, types | | it takes only an `Image`; how one is made is [std-image](../../std-image/README.md)'s |
| n/a | nest, chain | | it gives no value to use further |
| n/a | places | | the same rule as [write-text/places-in-a-method](../write-text/places-in-a-method.kav) |
| n/a | fails | | the fake clipboard never fails to take a picture; `Unavailable` needs a machine with no clipboard |
| [stages-test-needs-clipboard.cases.toml](../stages-test-needs-clipboard.cases.toml), row `std.clipboard.write_image` | stages | negative | a `test` block without `uses Clipboard` is refused at check |
