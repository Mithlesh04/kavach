# std.window.present

`win.present(pixels: [UInt8], width: Int, height: Int) ! WindowError` shows a picture the program made, four numbers a pixel (red, green, blue, opacity), row by row from the top, with no GPU. The size is a contract: `width` and `height` at least 1, and `pixels.len()` is `width * height * 4`. It needs `Window`. The fake window accepts the pixels and drops them, and still checks the size. Spec [14.22.5](../../../../docs/spec/14-standard-library/22-window/05-pixels.md).

| Case | Category | Check | About |
|---|---|---|---|
| [basic-fake-takes-an-image](basic-fake-takes-an-image.kav) | basic | positive | an `Image`'s pixels shown |
| [chain-pixels-made-in-a-loop](chain-pixels-made-in-a-loop.kav) | chain | positive | a gradient at the window's size |
| [misuse-pixels-are-uint8](misuse-pixels-are-uint8.kav) | misuse | negative | a `[Int]` of pixels |
| n/a | inputs, nest, edges | | wrong sizes and mixing with a GPU screen: in the conformance tests |
| n/a | forms, layout, types, places, mix, fails, recipes, stages | | experimental (spec 12.8): basic cases only until it is stable |
