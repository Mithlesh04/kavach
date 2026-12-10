# interop/bind/

The bindings `kavach build --lib --bind <languages>` writes for a Kavach library ([spec 10.10](../../docs/spec/10-modules-and-packages/10-a-library-for-other-languages.md#bindings-for-each-language), [decision 0221](../../docs/decisions/0221-calling-kavach-from-other-languages.md), [decision 0228](../../docs/decisions/0228-records-by-value-and-rust-bindings.md) for records by value and Rust). The crate `kavach-bind` turns the library's description (`compiler/lower/src/library.rs`) into one source file per language. Tests: `tools/cli/tests/bindings.rs` builds a library and calls it from each language.

| File | Writes |
|---|---|
| `src/lib.rs` | The languages `--bind` takes, and what the emitters share |
| `src/python.rs` | `<package>.py`, through `ctypes` |
| `src/csharp.rs` | `<Package>.cs`, through `DllImport` |
| `src/java.rs` | `<Package>.java`, through the FFM API (Java 22 or later) |
| `src/go.rs` | `<package>.go`, through cgo |
| `src/node.rs` | `<package>.js`, through the npm package `koffi` |
| `src/rust.rs` | `<package>.rs`, a Rust module with `extern "C"` and the standard library only |
