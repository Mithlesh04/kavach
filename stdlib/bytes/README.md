# stdlib/bytes/

`std.bytes`: the methods of `Bytes` written in Kavach ([spec 2.13](../../docs/spec/02-types/13-bytes.md)). The compiler adds the module to a program that calls one of them; the other methods of `Bytes` are built in.

| File | Contents |
|---|---|
| `bytes.kav` | `b.read_varint(at)` and `b.read_svarint(at)`: an unsigned or signed LEB128 number and where the bytes after it start |
