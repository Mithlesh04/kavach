# shared

`Shared<T>` is the only shared, changeable state: copies of a `Shared` are one value, and `update` takes its lock, so tasks on any number of cores never lose a change. `Weak<T>` points to a `Shared<T>` without keeping it alive. Spec [6.2](../../../docs/spec/06-memory.md#62-level-2-shared-state), [9.5](../../../docs/spec/09-concurrency/05-no-data-races.md#95-no-data-races).

## Dimensions

| File | Dimension | Check | About |
|---|---|---|---|
| n/a | limits | | a `Shared` holds any value; its limits are those of `T` |
| n/a | literals | | no literal: `Shared(v)` makes one, in `declare` |
| [declare.cases.toml](declare.cases.toml) | declare | positive, 4 rows | inferred, with `Shared<Int>` written, copied, taken from a list |
| n/a | convert | | the spec defines no conversion to or from a `Shared` |
| n/a | ops | | the spec defines no operator on a `Shared` |
| [shapes.matrix.toml](shapes.matrix.toml) | shapes | positive, matrix | each type of values.toml, the sized ones too (not floats: `==` on floats worked out while running warns, 1.8), alone, in a list or optional × `get` or `update_with` |

## Items

| Item | Folder |
|---|---|
| `shared.get` | [get](get/README.md) |
| `shared.update` | [update](update/README.md) |
| `shared.update_with` | [update-with](update-with/README.md) |
| `shared.weak`, `weak.shared` | [weak](weak/README.md) |

Already in the conformance tests ([tests/conformance/06-memory](../../conformance/06-memory/README.md)): `a-const-shared-cannot-be-replaced`, `a-let-given-a-new-shared-leaves-its-copies`, `a-shared-inside-a-dict-is-shared`, `a-shared-inside-a-record-or-list-is-shared`, `a-shared-keeps-its-type`, `a-value-holding-a-shared-lives-to-its-blocks-end`, `arena-shared-is-freed-when-it-ends`.
