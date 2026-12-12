# std-random

Usage cases for `std.random`: numbers from the system, numbers under a seed, and keys. Spec [14.15](../../../docs/spec/14-standard-library/15-random.md).

The spec fixes the generators (xoshiro256** and Threefry-2x32). A key's numbers depend only on the key, and decision 0181 gives every step, so keyed cases print the keys, uniforms and categorical indexes, worked out from those steps. Numbers from the system or from a seed are never printed: those cases check what the spec promises, a range, the same items, the same numbers again under one seed, and the contracts. `key.shuffle`'s order is not printed either, as 14.15 doesn't fix how `random.int` takes bits.

| Folder | Item | About |
|---|---|---|
| [int](int/README.md) | `std.random.int` | a whole number in a range |
| [float](float/README.md) | `std.random.float` | a number from 0.0 below 1.0 |
| [bool](bool/README.md) | `std.random.bool` | true or false |
| [pick](pick/README.md) | `std.random.pick` | one item, or `none` |
| [shuffle](shuffle/README.md) | `std.random.shuffle` | a copy in a random order |
| [bytes](bytes/README.md) | `std.random.bytes` | up to 65,536 random bytes |
| [seeded](seeded/README.md) | `std.random.seeded` | a block drawing from a seed |
| [key](key/README.md) | `std.random.key` | a key from a seed |
| [key-split](key-split/README.md) | `std.random.Key.split` | new keys from a key |
| [key-fold](key-fold/README.md) | `std.random.Key.fold` | the key for a number |
| [key-uniform](key-uniform/README.md) | `std.random.Key.uniform` | a number from a key |
| [key-categorical](key-categorical/README.md) | `std.random.Key.categorical` | an index by weights |
| [key-shuffle](key-shuffle/README.md) | `std.random.Key.shuffle` | a copy in the key's order |
| [mix-example-lines.cases.toml](mix-example-lines.cases.toml) | the keyed items | mix, positive, 6 rows: `example` lines and contracts with keyed results |

## Not covered yet

- `key.normal` and keys in a `gpu fn`: not built yet (14.15), and the spec gives no values for them.
- Values drawn from the system or a seed, and `key.shuffle`'s order: the spec doesn't fix them.
