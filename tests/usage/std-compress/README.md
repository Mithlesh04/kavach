# std-compress

Usage cases for `std.compress`: gzip, deflate, zstd, brotli and lz4. It needs no capability. Spec [14.21](../../../docs/spec/14-standard-library/21-compress.md).

The spec doesn't fix the compressed bytes, so cases check that decoding gives back what was encoded, never the compressed form itself.

| Folder | Item | About |
|---|---|---|
| [encode](encode/README.md) | `std.compress.encode` | compressing, at a level |
| [decode](decode/README.md) | `std.compress.decode` | decompressing, at most `most` bytes |
| [level-fits](level-fits/README.md) | `std.compress.level_fits` | each format's levels |
| [from-name](from-name/README.md) | `std.compress.from_name` | a format from a header name |
| [name](name/README.md) | `std.compress.Format.name` | a format's header name |
| [encode-bytes](encode-bytes/README.md) | `std.compress.encode_bytes` | compressing, with the format as a number |
| [decode-bytes](decode-bytes/README.md) | `std.compress.decode_bytes` | decompressing, with the format as a number |

## Tables for several items

Each row covers one item, named in its first column.

| File | Category | Check |
|---|---|---|
| [forms-named-arguments.cases.toml](forms-named-arguments.cases.toml) | forms | positive, 2 rows |
| [nest-in-a-comparison.cases.toml](nest-in-a-comparison.cases.toml) | nest | positive, 2 rows |
| [places-in-a-spawned-task.cases.toml](places-in-a-spawned-task.cases.toml) | places | positive, 2 rows |
