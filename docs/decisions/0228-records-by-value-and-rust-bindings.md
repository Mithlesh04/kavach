# 0228. Records by value across a library's C interface, and Rust bindings

- **Status:** Accepted (a maintainer, 2026-12-10)
- **Date:** 2026-12-10
- **Builds on:** [decision 0221](0221-calling-kavach-from-other-languages.md) (bindings, JSON values), [decision 0026](0026-a-library-for-other-languages.md) (`kavach build --lib`); spec [10.7](../spec/10-modules-and-packages/07-interop.md), [10.10](../spec/10-modules-and-packages/10-a-library-for-other-languages.md)

## Context

Decision 0221 left one value kind for later: "records of C types by value, as a C `struct`; they cross as JSON for now". A record of two `Float`s then costs a JSON text, a copy and a parse on each call, and C callers must write JSON by hand. A maintainer also asked for Rust among the `--bind` languages (2026-12-10).

`extern c` already passes records by value the other way, from Kavach to C (10.7): their layout and each system's rules for passing them (`compiler/kir/src/c_abi.rs`: Windows x64, x86-64 System V, Arm64) are written and tested.

## Options: which records cross by value

| Option | Crosses as a struct | Cost |
|---|---|---|
| A. Records of numbers, `Bool`s and such records | Plain data, the same in every language | The layout code exists |
| B. Plus `Ptr` fields | Pointers inside | A `Ptr` inside another type can't be exported today (10.10); each binding needs its pointer type |
| C. Plus text fields, as `char*` | Text inside | Who frees it, in every direction |

## Options: how the export takes them

| Option | C prototype | Cost |
|---|---|---|
| A. By value | `geometry_Point geometry_mid(geometry_Point a, geometry_Point b)` | Each system's rules, in both backends' export code |
| B. By pointer | `void geometry_mid(const geometry_Point* a, ..., geometry_Point* result)` | Simple, but not what a C programmer expects, and not what 0221 promised |

## Options: Rust bindings

| Option | What the crate needs | JSON values |
|---|---|---|
| A. A module with `extern "C"` and `#[link]`, standard library only | A `build.rs` line naming the folder | Text, as in Java |
| B. The same, with `serde_json` | A dependency | `serde_json::Value` |
| C. `libloading` | A dependency, loading at run time | Either |

## Decision

**Records of numbers, `Bool`s and such records cross by value as C structs (A, A); Rust bindings are one module with the standard library only (A).**

1. **Which.** A record type, not generic, with at least one field, whose fields are numbers, `Bool`s or such records, and none of them `secret`, crosses as a C struct named `<package>_<Record>`, laid out as `extern c` lays out a record. Any other record still crosses as JSON. A distinct type and a C union aren't records here.
2. **How.** By value, as the system's C passes a struct: the lowering makes, for each export that takes or gives one, a function that takes the struct's parts as C passes them (registers, the address of a copy, or a copy on the stack), reads the record from them, calls the export, and writes a record result to memory. The backends' export code follows a descriptor (`c_abi::export_descriptor`): which arguments are stack copies (`byval`), where the hidden result pointer is (`sret`), and which parts a small result comes back in. A function that can fail writes its record through `result`, as any value.
3. **Bindings.** Each language gets its own struct, laid out as C's: a `ctypes.Structure`, a C# `struct` (`LayoutKind.Sequential`, `bool` as one byte), a Java `record` with its `StructLayout`, a Go `struct` copied to and from the cgo struct, a `koffi.struct` (plain objects in and out), and a `#[repr(C)]` Rust `struct`.
4. **Rust.** `--bind rust` writes `<package>.rs`: a module that declares the exports in an `unsafe extern "C"` block with `#[link(name = "<package>")]`, wraps each in a safe function (`&str` in, `String` out, `Result<T, Error>` for a function that can fail, `Error { kind, variant, text }`, `Panicked` for a panic), and keeps JSON values as their text, with no dependency. A function taking a `Ptr` is an `unsafe fn`. `Float32` crosses as `float` in every language.

## Consequences

- A record of numbers costs a copy, not JSON, and C callers use it as any C struct.
- Both backends export it: LLVM through `byval` and `sret`, Cranelift through `StructArgument` and `StructReturn`.
- Bindings change for existing libraries: a record of numbers is now a struct, not a dict or JSON text (no users yet).
- Six emitters in `interop/bind/`, each tested by running its language (`tools/cli/tests/bindings.rs`), Rust through `cargo` with no network.

## Alternatives considered

- **By pointer:** simpler in the backends, but not C's way, and every binding would allocate.
- **`Ptr` and text fields in structs:** who owns the memory has no good answer across five languages yet.
- **`serde_json` or `libloading` in the Rust bindings:** a dependency for every crate that uses the library; JSON as text is what Java has too.

## Open questions

1. Records C passes on the stack after Arm64's registers run out go as words (`Pushed`, 10.7); exports take them the same way, untested on Arm64 hardware.

- 2026-12-10: a maintainer accepted this record and chose JSON values as text in the Rust bindings, not `serde_json::Value`.
