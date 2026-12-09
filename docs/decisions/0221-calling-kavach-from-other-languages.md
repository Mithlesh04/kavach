# 0221. Calling Kavach from other languages, and them from Kavach

- **Status:** Proposed (for a maintainer's review)
- **Date:** 2026-12-10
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

**Reuse `kavach build --lib` and the C ABI; add generated bindings and a contained panic; add nothing new for Kavach calling others.**

1. **Bindings (option B).** `kavach build --lib --bind <language>` (several separated by commas) writes, beside the library and its header, one source file per language that uses only what the language ships with: `<package>.py` (`ctypes`), `<Package>.cs` (`LibraryImport`), `<Package>.java` (FFM), `<package>.go` (cgo). Each loads the library, declares each export with its types, copies text in, copies text out and frees it with `<package>_free`, and turns an error code into the language's own error: a Python exception, a C# or Java exception, Go's `(T, error)`, each naming the variant and holding `<package>_last_error()`'s text. A flag of `--lib`, not a separate command: the bindings come from the same build as the library, so they never disagree with it. The emitters read the description the header is made from (`compiler/lower/src/library.rs`).
2. **A contained panic (option B).** A panic in an export with `!` stops only that call: the export returns `<PACKAGE>_PANICKED` (-1, named in the header), `<package>_last_error()` gives `panicked: <message> at <file>:<line>`, and the library's lock is let go of. LLVM-built libraries only; a Cranelift-built library, and an export without `!`, end the process as today.
3. **Capabilities (option A).** An export runs with what its `uses` clause lists; the host is the program's owner. The header shows it in a comment above each function, and the bindings in their doc comments. `kavach build --lib` prints each export's capabilities, and `kavach audit` lists them as it lists `main`'s.
4. **Values (options A and B now, C later).** Records of C types cross by value, as `extern c` passes them. Every crossing is a copy: Kavach never lends the host a value it owns, and the host frees what it is given with `<package>_free`. A `Ptr` stays the one exception, under the program's own promise. JSON text for other values waits for a host that needs it.
5. **Kavach calling others (options A, B, C).** No new mechanism: the C ABI for libraries in the same process, `std.process` with JSON for a program in any language, HTTP and gRPC for services. Embedding a runtime (option D) stays in Phase 3 as `extern python` and `extern js`, and when it comes, it is built on `extern c library` in a package, not in the compiler.
6. **Node.js** gets bindings once a maintainer chooses its way (question 1, below); until then it uses the header through any FFI package.

## Consequences

- Python, C#, Java and Go programs call a Kavach library with one import and no glue of their own.
- A server in another language survives a bug in a Kavach function that can fail.
- Four emitters to keep, one per language, each a few hundred lines of Rust: one file per language in a new crate, `interop/bind/`.
- Each emitter needs a test that runs the language itself: Python, .NET, a JDK 22 or later, and Go, on the build box, not on every contributor's machine. A missing language is a failing test there, never a skipped one.
- The export's C function catches unwinding, and must never let it reach the host's frames, which would be undefined behaviour.
- `extern python` and `extern js` keep their place in 10.7 for Phase 3.

## Alternatives considered

- **A separate `kavach bind <language>` command:** it would compile the library again, and could be run against a different version of it than the one shipped.
- **Native addons per language (option C above):** rejected in decision 0026, for one build per runtime version.
- **Loader packages per ecosystem (option D above):** five packages to publish and keep in step, and type mistakes found only when the program runs.
- **Every export returning a status code:** catches every panic, but makes the header worse for C, its first user; the bindings would hide it, plain C wouldn't.
- **Capabilities granted by the host, or a ceiling in `kavach.toml`:** the host runs in the same process with every right already; a grant would guard against nothing it doesn't control.
- **Handles to Kavach values:** counts kept across the boundary, and a forgotten release leaks; copies are simpler and safe.
- **Embedding Python, Java or Node.js now:** each runtime's threads, versions and lock; and `std.process` with JSON already reaches them, with crash isolation.

## Questions for a maintainer

1. **Node.js:** a generated Node-API addon in C (needs `node-gyp` and a C compiler on the user's machine), or JavaScript for the npm package `koffi` (an outside dependency of the user's program), or nothing until Node ships an FFI of its own?
2. **Panics:** contain them only in exports with `!` (recommended), or change every export to return a status code?
3. **Values:** is JSON text for records, lists and maps wanted now, or only when a host asks for it (recommended)?
4. **Embedding:** keep `extern python` and `extern js` in the spec for Phase 3, or remove them in favour of packages built on `extern c library`?
