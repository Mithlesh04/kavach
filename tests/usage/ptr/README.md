# ptr

`Ptr<T>`: the address of `T` values in memory Kavach doesn't manage, as C has it. Every operation on one is allowed only inside `unsafe { … }`, in a package with `unsafe = true`, and runs in native code, so every case here is `Only: native`, but one: under `kavach run` the interpreter stops at the first pointer operation as a panic does, naming `kavach run --native` ([read-volatile](read-volatile/README.md)'s stages case). Spec [6.4](../../../docs/spec/06-memory.md#64-level-4-unsafe), [6.5](../../../docs/spec/06-memory.md#65-hardware-registers-volatile-memory).

The cases read and write only memory from `alloc`, never a device's real address: that would change the host.

| Item | Covers | Spec |
|---|---|---|
| [read-volatile](read-volatile/README.md) | `p.read_volatile()`: the value at `p`, read each time | 6.5 |
| [write-volatile](write-volatile/README.md) | `p.write_volatile(v)`: store `v` at `p`, each time | 6.5 |
| [at](at/README.md) | `Ptr.at(address)`: the pointer to an address | 6.5 |
| [address](address/README.md) | `p.address()`: the address as an `Int` | 6.5 |

## Not covered yet

- **The dimensions** (`limits`, `literals`, `declare`, `convert`, `ops`). A pointer has no literal and no range the spec gives, and its operators are C's pointer syntax, used in [syntax/unsafe](../syntax/unsafe/README.md).
- **6.4's operations as items of their own**: `alloc`, `free`, `read`, `write`, `text`, `text_ansi`, `bytes`, `from_int`, `call`, `offset` and `cast`. Cases in [syntax/unsafe](../syntax/unsafe/README.md) use most of them.
- **`kavach svd`**: a tool that writes a module, not a part of the language a program calls.
