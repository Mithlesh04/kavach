# 14.17 std.clipboard

The system clipboard, behind the capability `Clipboard` (8.1): what a person copied can be private (a password, a message), so reading it needs permission, and so does writing over it.

| Function | Gives |
|---|---|
| `clipboard.read_text() -> String ! ClipboardError uses Clipboard` | The clipboard's text; fails with `Empty` when it holds none |
| `clipboard.write_text(text) ! ClipboardError uses Clipboard` | Puts `text` on the clipboard, in place of what was there. Empty text is text too: `read_text` then gives `""`, not `Empty` |
| `clipboard.read_image() -> Image? ! ClipboardError uses Clipboard` | The clipboard's picture as a `std.image` `Image` (14.29); `none` when it holds no picture |
| `clipboard.write_image(img) ! ClipboardError uses Clipboard` | Puts the picture `img` on the clipboard, in place of what was there |
| `clipboard.read_html() -> String? ! ClipboardError uses Clipboard` | The clipboard's HTML; `none` when it holds none |
| `clipboard.write_html(html, text) ! ClipboardError uses Clipboard` | Puts `html` on the clipboard, with `text` for programs that paste only text, in place of what was there |
| `clipboard.read_files() -> [String]? ! ClipboardError uses Clipboard` | The paths of the files copied, as a file manager copies them; `none` when it holds none |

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

HTML is copied with a plain-text twin: a program that pastes HTML (a word processor, a mail editor) takes `html`, and one that pastes only text takes `text`, which `read_text` gives too.

```kavach
use std.clipboard

fn main() ! Error uses Clipboard, Console {
    try clipboard.write_html("<b>order 7</b> refunded", "order 7 refunded")
    print(try clipboard.read_text())            // order 7 refunded
    if let html = try clipboard.read_html() {
        print(html.contains("<b>order 7</b>"))  // true
    }
}
```

- `read_html` gives the HTML as the system holds it. Windows and Linux give back what was written; macOS wraps it in a whole document (`<html>`, `<head>`, `<body>`), and HTML another program copied may be either. Empty HTML reads as `none` (accepted as built by a maintainer, 2026-12-09).
- `read_files` gives each file's full path, in the order they were copied. An empty list reads as `none` (accepted as built by a maintainer, 2026-12-09). Writing a list of files is not in yet (open question 14).
- On Linux with X11, text, HTML or a picture a program writes stays on the clipboard only while the program runs, as X11 keeps it with the program that wrote it; a clipboard manager (most desktops have one) keeps it after.
- Under `kavach test` the clipboard is a fake in memory that starts empty (11.5) and holds text, a picture, or HTML with its text as the real one does, so a test never reads or changes the real one. It never holds files, as nothing in Kavach writes them: `read_files` gives `none` there.
- The clipboard comes through the `arboard` crate ([decision 0066](../../decisions/0066-clipboard-through-arboard.md)), pictures through its `image-data` feature ([decision 0176](../../decisions/0176-clipboard-images.md)), HTML and files through its `html` and `file_list`. Writing a list of files, and other kinds of content, are an open question (14).
