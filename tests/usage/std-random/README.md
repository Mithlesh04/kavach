# std-random

Usage cases for `std.random`: numbers from the system, numbers under a seed, and keys. Spec [14.15](../../../docs/spec/14-standard-library/15-random.md).

The spec fixes the generators (xoshiro256** and Threefry-2x32) but lists no drawn values, so no case prints a drawn number. Each checks what the spec promises: a range, the same items, the same numbers again under one seed or one key, and the contracts.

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

## Not covered yet

- `key.normal` and keys in a `gpu fn`: not built yet (14.15), and the spec gives no values for them.
- Drawn values themselves: the spec names the algorithms but lists no outputs, and a case's result must come from the spec, never from a run.
