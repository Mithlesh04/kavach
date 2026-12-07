# std-text

The `std.text` module ([14.9](../../../docs/spec/14-standard-library/09-text-and-collections.md)): finding numbers inside text, and the four Unicode normal forms. Each function has a folder. `std.collections`, in the same spec section, is not in this group.

## Items

| Item | Positive | Negative | Failure | Files |
|---|---|---|---|---|
| [std.text.find_float](find-float/README.md) | 11 | 1 | 0 | 7 |
| [std.text.find_int](find-int/README.md) | 15 | 1 | 0 | 8 |
| [std.text.find_ints](find-ints/README.md) | 13 | 1 | 0 | 7 |
| [std.text.nfc](nfc/README.md) | 13 | 1 | 0 | 7 |
| [std.text.nfd](nfd/README.md) | 12 | 1 | 0 | 7 |
| [std.text.nfkc](nfkc/README.md) | 12 | 1 | 0 | 7 |
| [std.text.nfkd](nfkd/README.md) | 12 | 1 | 0 | 7 |

## Tables for several items

Each row covers one item, named in its first column.

| File | Category | Check |
|---|---|---|
| [forms-named-argument.cases.toml](forms-named-argument.cases.toml) | forms | positive, 7 rows |
| [places-in-a-for-loop.cases.toml](places-in-a-for-loop.cases.toml) | places | positive, 7 rows |
| [mix-in-a-record.cases.toml](mix-in-a-record.cases.toml) | mix | positive, 7 rows |
