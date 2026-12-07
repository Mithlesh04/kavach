# 14.17 std.clipboard

The system clipboard, behind the capability `Clipboard` (8.1): what a person copied can be private (a password, a message), so reading it needs permission, and so does writing over it.

| Function | Gives |
|---|---|
| `clipboard.read_text() -> String ! ClipboardError uses Clipboard` | The clipboard's text; fails with `Empty` when it holds none |
| `clipboard.write_text(text) ! ClipboardError uses Clipboard` | Puts `text` on the clipboard, in place of what was there. Empty text is text too: `read_text` then gives `""`, not `Empty` |
| `clipboard.read_image() -> Image? ! ClipboardError uses Clipboard` | The clipboard's picture as a `std.image` `Image` (14.29); `none` when it holds no picture |
| `clipboard.write_image(img) ! ClipboardError uses Clipboard` | Puts the picture `img` on the clipboard, in place of what was there |

`ClipboardError` is `Empty`, or `Unavailable(reason)` on a machine with no clipboard (a server, a container, a terminal with no desktop).

```kavach
use std.clipboard

fn main() ! Error uses Clipboard, Console {
    try clipboard.write_text("order 7: refunded")
    print(try clipboard.read_text())       // order 7: refunded
}
```

The clipboard holds one thing at a time: writing a picture replaces the text, and writing text replaces the picture. A picture's pixels are four `UInt8`s each (red, green, blue, opacity), row by row from the top, as everywhere in `std.image`; the system's own format (PNG, BMP, TIFF) is converted on the way in and out.

```kavach
use std.clipboard
use std.image

fn main() ! Error uses Clipboard, Console {
    const red = image.new(2, 1, [255, 0, 0, 255, 255, 0, 0, 255])
    try clipboard.write_image(red)
    if let back = try clipboard.read_image() {
        print(`{back.width} × {back.height}`)    // 2 × 1
    }
}
```

- On Linux with X11, text or a picture a program writes stays on the clipboard only while the program runs, as X11 keeps it with the program that wrote it; a clipboard manager (most desktops have one) keeps it after.
- Under `kavach test` the clipboard is a fake in memory that starts empty (11.5) and holds text or a picture as the real one does, so a test never reads or changes the real one.
- The clipboard comes through the `arboard` crate ([decision 0066](../../decisions/0066-clipboard-through-arboard.md)), pictures through its `image-data` feature ([decision 0176](../../decisions/0176-clipboard-images.md)). Other kinds of content (HTML, files) are an open question (14).
