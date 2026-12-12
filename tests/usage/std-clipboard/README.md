# std-clipboard

Usage tests for `std.clipboard` ([spec 14.17](../../../docs/spec/14-standard-library/17-clipboard.md)). Every case runs under `kavach test`, where the clipboard is a fake in memory that starts empty, or is a compile error: none reads or changes the machine's clipboard.

| Item | Covers | Cases |
|---|---|---|
| [write-text](write-text/README.md) | `clipboard.write_text` | 10 |
| [read-text](read-text/README.md) | `clipboard.read_text`, `ClipboardError` | 7 |
| [write-image](write-image/README.md) | `clipboard.write_image`, `clipboard.read_image` | 7 |
| [write-html](write-html/README.md) | `clipboard.write_html` | 10 |
| [read-html](read-html/README.md) | `clipboard.read_html` | 9 |
| [read-files](read-files/README.md) | `clipboard.read_files` | 8 |
| [stages-test-needs-clipboard.cases.toml](stages-test-needs-clipboard.cases.toml) | `stages` of all six | 6 (6 negative) |
