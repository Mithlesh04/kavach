# ptr

`Ptr<T>`: the address of `T` values in memory Kavach doesn't manage, as C has it. Every operation on one is allowed only inside `unsafe { … }`, in a package with `unsafe = true`, and runs in native code, so every case here is `Only: native`, but one: under `kavach run` the interpreter stops at the first pointer operation as a panic does, naming `kavach run --native` ([read-volatile](read-volatile/README.md)'s stages case). Spec [6.4](../../../docs/spec/06-memory.md#64-level-4-unsafe), [6.5](../../../docs/spec/06-memory.md#65-hardware-registers-volatile-memory).

The cases read and write only memory from `alloc`, never a device's real address: that would change the host.

| Item | Covers | Spec |
|---|---|---|
| [read-volatile](read-volatile/README.md) | `p.read_volatile()`: the value at `p`, read each time | 6.5 |
| [write-volatile](write-volatile/README.md) | `p.write_volatile(v)`: store `v` at `p`, each time | 6.5 |
| [at](at/README.md) | `Ptr.at(address)`: the pointer to an address | 6.5 |
| [address](address/README.md) | `p.address()`: the address as an `Int` | 6.5 |
| [alloc](alloc/README.md) | `alloc(n)`: `n` values from C's `calloc`, set to zero | 6.4 |
| [free](free/README.md) | `free(p)`: the memory given back with C's `free` | 6.4 |
| [read](read/README.md) | `p.read(i)`: the `i`th value; `p[i]` and `*p` | 6.4 |
| [write](write/README.md) | `p.write(i, v)`: set the `i`th value; `p[i] = v` and `*p = v` | 6.4 |
| [text](text/README.md) | `p.text()`: C text up to the first zero, UTF-8 or UTF-16 | 6.4, 10.7 |
| [text-ansi](text-ansi/README.md) | `p.text_ansi()`: C text in the system's ANSI code page | 6.4, 10.7 |
| [bytes](bytes/README.md) | `p.bytes(n)`: `n` bytes copied into `Bytes` | 6.4 |
| [from-int](from-int/README.md) | `Ptr.from_int(n)`: the pointer to the address `n` | 6.4 |
| [offset](offset/README.md) | `p.offset(n)`: the address `n` bytes on | 6.4 |
| [cast](cast/README.md) | `p.cast<U>()`: the same address as a `Ptr<U>` | 6.4 |
| [call](call/README.md) | `p.call(a, b)`: the C function at `p`, called | 10.7 |

## Not covered yet

- **The dimensions** (`limits`, `literals`, `declare`, `convert`, `ops`). A pointer has no literal and no range the spec gives, and its operators are C's pointer syntax, used in [syntax/unsafe](../syntax/unsafe/README.md).
- **`kavach svd`**: a tool that writes a module, not a part of the language a program calls.
