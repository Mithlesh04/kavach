# 0221. Calling Kavach from other languages, and them from Kavach

- **Status:** Accepted (a maintainer's choices, 2026-12-10)
- **Date:** 2026-12-10
- **Note (2026-12-16):** point 2 holds for a library built with Cranelift too, as its code now unwinds and frees (0160's note).
- **Builds on:** [decision 0026](0026-a-library-for-other-languages.md) (`kavach build --lib`), [decision 0035](0035-library-calls-overlap.md) (calls from many threads), [decision 0065](0065-a-panic-stops-only-its-task.md) and [decision 0160](0160-a-panic-frees-what-its-task-held.md) (a panic stops only its task); spec [10.7](../spec/10-modules-and-packages/07-interop.md), [10.10](../spec/10-modules-and-packages/10-a-library-for-other-languages.md)

## Context

Phase 2 item 3 of the [to-do](../vision/todo.md) asks that programs already in use (Node.js, Java, Go, Python, C#, …) can call Kavach programs, and be called by them. Much of it is built:

- **Over the network:** HTTP/JSON (14.11) and gRPC (14.14), checked against Python's `grpcio`, with TLS and mutual TLS (14.10).
- **In one process, others calling Kavach:** `kavach build --lib` makes a shared library with a C header. Numbers, `Bool`, `Ptr` and text cross, errors come back as return codes with `<package>_last_error()`, and calls from many threads run at once (10.10).
- **In one process, Kavach calling others:** `extern c` and `extern c library` call anything with a C ABI, with text, records by value, callbacks and `Shared` user data (10.7).
- **As another program:** `std.process` runs any program under a `Process("name")` capability (14.23), and `std.json` reads and writes any value (decision 0132).

What is missing, and what this record decides:

1. Each host language must still write its own glue against the C header: load the library, declare each function, copy text in and out, free text with `<package>_free`, and turn an error code into its own kind of error. That is where people make mistakes.
2. A panic in a library call ends the host's whole process, a Python or Java server included.
3. The spec doesn't say which capabilities an exported function runs with.
4. Only C-shaped values cross: a record, a list or a map can't.
5. The spec doesn't say how Kavach should call Python, Java, Node.js or C# code, other than `extern python` and `extern js`, planned for Phase 3.

## Options: other languages calling Kavach

| Option | What the host writes | Cost to Kavach | Safety |
|---|---|---|---|
| A. The C header only (today) | All glue by hand, per language | None | Text freeing and error codes are easy to get wrong |
| B. Bindings generated from the header's own description | One import | One small emitter per language, fed what already makes the header | Copies and frees are generated, the same for every function |
| C. A native addon per language (Node-API, JNI, a CPython extension) | One import | A C compiler and each runtime's headers at build time; one build per runtime version | As B, plus each runtime's own rules |
| D. One loader package per ecosystem (`pip install kavach`, an npm package, a Maven artifact) that reads a library's description when it runs | One import plus a dependency | Publishing and keeping packages in five ecosystems | As B, checked only when the program runs |

Each language can call C without C glue, through what it ships with:

| Language | Built-in way to call C | Compile step |
|---|---|---|
| Python | `ctypes` | None |
| C# | `[LibraryImport]` (.NET 7 on), `[DllImport]` | None |
| Java | The FFM API (`java.lang.foreign`, final in Java 22) | None |
| Go | cgo, with the header as it is | Go's own (needs a C compiler, as cgo always does) |
| Node.js | None in its stable releases; a Node-API addon (needs `node-gyp` and a C compiler), or an npm FFI package such as `koffi` | Depends on the choice |

So B gives generated source files and no compiled glue for four of the five. C was already rejected in decision 0026 (one build per runtime version). D trades a generated file for packages Kavach must publish and keep in step.

## Options: a panic in a library call

| Option | What the host sees | Cost |
|---|---|---|
| A. End the process (today, 10.10) | Its process gone | None |
| B. Stop only the call, as a task's panic is stopped (decision 0065) | An error code, `<PACKAGE>_PANICKED` (-1), and the panic's text in `<package>_last_error()` | The export's small C function catches the unwinding, as a task's start does; the library's lock (decision 0035) is let go of. LLVM-built libraries only: Cranelift can't unwind on Windows (decision 0160) |
| C. Every export returns a status code, so a function that can't fail can report a panic too | Every C signature changes: `int32_t geometry_area(double w, double h, double* result)` | The header is harder to use from plain C |

Under B, a function without `!` has no return code to carry a panic: it ends the process as today. A host that must survive a bug calls a function with `!`, as a Kavach program contains a panic by running the part in a task.

## Options: capabilities across the boundary

| Option | Rule |
|---|---|
| A. The host is the program's owner, as `main` is (8.1, rule 4) | An export may use what its `uses` clause lists, which a `pub` function must write already (8.1, rule 3). The header and the bindings show it |
| B. The host grants capabilities when it loads the library (`<package>_grant("Fs(./data)")`) | A call fails with `Denied` for what wasn't granted |
| C. A ceiling in the library's `kavach.toml` (`[lib] can = [...]`) | A compile error for an export that uses more |

The host is native code in the same process: it can already do anything the library could, so B and C guard against nothing the host doesn't control. What matters is that the host can see what each function does, and A shows it.

## Options: values that cross

| Option | What crosses | Cost |
|---|---|---|
| A. C types only (today) | Numbers, `Bool`, `Ptr`, text, errors | None |
| B. Plus records of C types by value | A C `struct`, laid out as `extern c` already lays it out (10.7) | Small: the layout code exists |
| C. Plus any other value as JSON text | A record, list, map or union as UTF-8 JSON, decoded by the bindings into the host's own values | `json.of` and `json.decode<T>` exist for every value (decision 0132); a copy and a parse per call |
| D. Handles to Kavach values (`<package>_list_get(h, i)`, `<package>_release(h)`) | A reference to a Kavach value the host holds | Counts kept across the boundary, a release the host can forget, many more exports |

## Options: Kavach calling other languages

| Option | Reaches | Cost | Safety |
|---|---|---|---|
| A. The C ABI (built, 10.7) | C, C++ (`extern "C"`), Rust, Zig, Go (`-buildmode=c-shared` with `//export`), Swift (`@_cdecl`), .NET with Native AOT (`UnmanagedCallersOnly`) | None | `unsafe`, so a dependency allowed it may do anything (10.12) |
| B. Another program, with JSON over its input and output (built, 14.23) | Every language, a script included | A process start and a parse per message | `Process("name")`; the other program can't touch Kavach's memory, and its crash isn't Kavach's |
| C. The network (built: HTTP, gRPC) | Every service | A server on the other side | `Net(host, port)`, TLS |
| D. Embedding a runtime (CPython's C API, JNI's invocation API, .NET's `hostfxr`, `libnode`) | Python, Java, C#, Node.js in the same process | Each runtime's versions; their threads call back on threads Kavach doesn't run on, which panic (10.7); Python's GIL | `Foreign` (10.7) |

## Decision

**Reuse `kavach build --lib` and the C ABI; add generated bindings, a contained panic and JSON for other values; add nothing new for Kavach calling others.** A maintainer answered the questions on 2026-12-10: Node.js through `koffi`; panics caught only in exports with `!`; JSON for lists, dicts and records now; `extern python` and `extern js` become packages.

1. **Bindings (option B).** `kavach build --lib --bind <languages>` (several separated by commas) writes, beside the library and its header, one source file per language: `<package>.py` (`ctypes`), `<Package>.cs` (`DllImport`), `<Package>.java` (FFM), `<package>.go` (cgo) and `<package>.js` (the npm package `koffi`, the one outside package, as Node.js has no FFI of its own). Each loads the library, declares each export with its types, copies text in, copies text out and frees it with `<package>_free`, turns JSON text into the language's own values, and turns an error code into the language's own error: a Python exception, a C# or Java exception, a JavaScript `Error`, Go's `(T, error)`, each naming the variant and holding `<package>_last_error()`'s text. A flag of `--lib`, not a separate command: the bindings come from the same build as the library, so they never disagree with it. The emitters live in `interop/bind/` and read the description the header is made from (`compiler/lower/src/library.rs`).
2. **A contained panic (option B).** A panic in an export with `!` stops only that call: the export returns `<PACKAGE>_PANICKED` (-1, named in the header), `<package>_last_error()` gives `panicked: <message> at <file>:<line>`, what the call held is let go of, and the library's lock is given back. The export runs the call through the runtime's `kv_lib_guard`, which catches the unwinding before it reaches the caller's frames. LLVM-built libraries only; in a Cranelift-built library, and in an export without `!`, a panic ends the process as before.
3. **Capabilities (option A).** An export runs with what its `uses` clause lists; the host is the program's owner. The header shows it in a comment above each function, and the bindings in their doc comments.
4. **Values (options A and C).** Numbers, `Bool`, `Ptr` and text cross as before. Every other value, a record, a list, a dict, an optional or a union, crosses as UTF-8 JSON text: `kavach build --lib` adds a wrapper function for each such export that decodes its JSON arguments with `json.decode<T>` (a panic when the text isn't JSON of `T`) and gives its value through `json.stringify`. A function whose wrapper doesn't compile, because a value has no JSON form, isn't exported, and the build says why. Every crossing is a copy: Kavach never lends the host a value it owns. A `Ptr` stays the one exception, under the program's own promise.
5. **Kavach calling others (options A, B, C).** No new mechanism: the C ABI for libraries in the same process, `std.process` with JSON for a program in any language, HTTP and gRPC for services. Embedding a runtime (option D) leaves the language: `extern python` and `extern js` are removed from spec 10.7, and calling Python or JavaScript in the same process becomes a package built on `extern c library` (CPython's C API, Node-API).

Not yet: records of C types by value, as a C `struct` (option B of values); they cross as JSON for now.

Built 2026-12-10: records by value as C structs, and Rust as a sixth `--bind` language ([decision 0228](0228-records-by-value-and-rust-bindings.md)).

## Consequences

- Python, C#, Java, Go and Node.js programs call a Kavach library with one import and no glue of their own.
- A server in another language survives a bug in a Kavach function that can fail.
- Five emitters to keep, one file per language, in `interop/bind/`.
- Each emitter has a test that runs the language itself (`tools/cli/tests/bindings.rs`): Python everywhere; Node.js with `koffi`, Go, .NET and a JDK 22 or later on Linux, on the build box. A missing language is a failing test there, never a skipped one.
- A JSON value costs a copy and a parse on each call; numbers and text cost what they did.
- `Foreign`, the capability for calling Python and JavaScript, stays for those packages.

## Alternatives considered

- **A separate `kavach bind <language>` command:** it would compile the library again, and could be run against a different version of it than the one shipped.
- **Native addons per language (option C above):** rejected in decision 0026, for one build per runtime version.
- **Loader packages per ecosystem (option D above):** five packages to publish and keep in step, and type mistakes found only when the program runs.
- **Every export returning a status code:** catches every panic, but makes the header worse for C, its first user; the bindings would hide it, plain C wouldn't.
- **Capabilities granted by the host, or a ceiling in `kavach.toml`:** the host runs in the same process with every right already; a grant would guard against nothing it doesn't control.
- **Handles to Kavach values:** counts kept across the boundary, and a forgotten release leaks; copies are simpler and safe.
- **Embedding Python, Java or Node.js now:** each runtime's threads, versions and lock; and `std.process` with JSON already reaches them, with crash isolation.

## Questions answered (2026-12-10)

1. **Node.js:** through the npm package `koffi`.
2. **Panics:** caught only in exports with `!`; in others a panic ends the process.
3. **Values:** JSON text for lists, dicts and nested records now, with C types as before.
4. **Embedding:** `extern python` and `extern js` are removed from the spec; they become packages built on `extern c library`.
