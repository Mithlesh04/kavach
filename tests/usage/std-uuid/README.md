# std-uuid

Usage cases for `std.uuid`: 128-bit identifiers, random or ordered by time, read from text and written as text. Spec [14.36](../../../docs/spec/14-standard-library/36-uuid.md).

The random bits of `v4` and `v7` come from the system, so no case prints a new UUID. Each checks what the spec fixes: the version, the text's shape, the same UUID under one seed, and, on a clock frozen in a `test` block (14.4), the time in a `v7`'s first 48 bits. Every other case starts from text or from the two halves, whose results the spec gives.

| Folder | Item | About |
|---|---|---|
| [v4](v4/README.md) | `std.uuid.v4` | a random UUID |
| [v7](v7/README.md) | `std.uuid.v7` | a UUID ordered by time |
| [parse](parse/README.md) | `std.uuid.parse` | a UUID read from its text |
| [uuid](uuid/README.md) | `std.uuid.Uuid` | the record of two halves, equality, JSON |
| [uuid-version](uuid-version/README.md) | `std.uuid.Uuid.version` | its version |
| [uuid-display](uuid-display/README.md) | `std.uuid.Uuid.display` | its text, lower case |
| [uuid-compare](uuid-compare/README.md) | `std.uuid.Uuid.compare` | the order of their bits |

## Not covered yet

- Two `v7`s made in one millisecond: their order is random (14.36), so no case compares them.
- A clock frozen before 1970 or past 2^48 milliseconds: the spec says only that the milliseconds since 1970 go in the first 48 bits.
