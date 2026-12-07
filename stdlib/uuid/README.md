# stdlib/uuid/

`std.uuid`: UUIDs as RFC 9562 defines them ([spec 14.36](../../docs/spec/14-standard-library/36-uuid.md)). Everything is Kavach code on `std.random` and the clock; JSON holds a `Uuid` as its text, which the runtime reads and writes (`runtime/core/src/json/uuid.rs`).

| File | Contents |
|---|---|
| `uuid.kav` | `Uuid`, its text (`display`), `version` and order; `UuidError`; `uuid.parse`, `uuid.v4` (random) and `uuid.v7` (ordered by time) |
