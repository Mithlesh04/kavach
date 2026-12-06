# 0182. Packages carry C sources; prebuilt libraries later

- **Status:** Accepted (a maintainer chose 2026-12-06)
- **Date:** 2026-12-06
- **Changes:** spec [10.7](../spec/10-modules-and-packages/07-interop.md#c-files-in-a-package), [10.11](../spec/10-modules-and-packages/11-settings-reference.md#kavachtoml)

## Context

A package that wraps a C library calls it with `extern c "name"` (spec 10.7), and `kavach build` links the system's library of that name. That works where every machine has the library. It fails where none does: SQLite has no system library on Windows, so the SQLite package can't be built there without the user installing and pointing at one by hand.

The SQLite package also needs C compile settings (`SQLITE_ENABLE_COLUMN_METADATA`, so a query check can say which columns may be NULL), which a system's library doesn't let it choose.

Two ways out: the package carries the C source files and the build compiles them, or the package carries a compiled library for each system. A maintainer chose (2026-11-14) which compiler compiles them: the system's (`cc`, `clang`, MSVC), then `zig cc` when it is installed, else an error that says how to get one. On 2026-12-06 a maintainer chose C sources now, prebuilt libraries later.

## Decision

1. **`[c]` in `kavach.toml`** lists a package's C files and their defines, the smallest form:

   ```toml
   [c]
   sources = ["c/sqlite3.c"]
   defines = ["SQLITE_ENABLE_COLUMN_METADATA", "SQLITE_THREADSAFE=1"]
   ```

   `sources` are `.c` files relative to `kavach.toml`, inside the package's folder. Each of `defines` is `NAME` or `NAME=value`, for every file of the package.
2. **The library's name is the package's name.** `extern c "<package name>"` declares functions of the package's C files: they are linked into the program, and no system library of that name is looked for. No new key.
3. **Unsafe.** C code is unchecked, so a package with `[c] sources` needs `unsafe = true`, and a package that depends on it allows that in its entry, as for any unsafe dependency (spec 10.12).
4. **The compiler.** On Windows, MSVC's `cl.exe`, found as `link.exe` is (the Build Tools that linking needs anyway), with `/O2 /MT /Gy`: `/MT` is the static C runtime the program links. Elsewhere `CC` when set, then `cc`, then `clang`, then `zig cc`, the first that runs, with `-O2 -fPIC -ffunction-sections -fdata-sections`. Defines become `/D` or `-D`. When none is found, the error says what to install.
5. **Where objects go, and caching.** Objects go to `.kavach/tmp/c/` of the project being built (spec 10.3), and are kept between builds. Each object's name holds a hash of the C file, the `.h` files in its folder, the defines, the flags and the compiler (its path, and on systems with `--version` its version text). A build reuses an object whose hash matches, so SQLite is compiled once, not on every build; when the hash changes, the old object of that file is removed.
6. **Where it works.** `kavach build`, `kavach build --lib`, and the native program `kavach test` builds for the tests that reach C (spec 11.2): all link through `compiler/link`, which compiles the files before linking. `kavach run --native` doesn't compile them yet: it says so and names `kavach build`. The interpreter stops at a C call, as always.
7. **Later: prebuilt libraries.** A package carrying a compiled library per system (a `.lib` or `.a` and the system it is for), used instead of compiling, is left for later. So are include folders, flags per file, C++ files and `run --native`.

## Consequences

- The SQLite package builds on Windows with nothing installed beyond what `kavach build` needs already, and chooses its own compile settings.
- The first build of such a package takes longer: SQLite's one file takes tens of seconds to compile with optimization. Later builds reuse the object.
- A build needs a C compiler only when a package in it has C files. On Windows the compiler comes with the linker; on Linux and macOS `cc` usually does too.
- A header in another folder isn't part of the hash: a change there needs the C file touched, or `.kavach/tmp/c/` removed. SQLite's amalgamation is one file, so this doesn't touch it.
- A dependency's C code runs inside the program with no checks, as `unsafe` code does; `unsafe = true` in the dependency's entry says that someone chose to allow it.

## Alternatives considered

- **Prebuilt libraries first:** one compiled library per system and architecture, rebuilt for each SQLite release, and no way to change defines. Left for later, for code that is hard to compile.
- **A `library` key naming the `extern c` block:** one more setting. The package's name is enough for now; a package that wants to switch between its own C files and a system library is the prebuilt step's question.
- **Compiling with the `cc` crate inside the compiler:** it is built for `build.rs` scripts and reads Cargo's environment variables. Finding the compiler takes a few lines here, and `cc::windows_registry`, already used to find `link.exe`, finds `cl.exe`.
- **Objects in each build's own folder, compiled every time:** simplest, but SQLite would add tens of seconds to every build and every native test run.
- **Include folders and per-file flags now:** nothing needs them yet. Rejected until a package does.

## Note, 2026-12-06

`kavach run --native` with a package's C files, left for later in points 6 and 7, is built (spec [10.7](../spec/10-modules-and-packages/07-interop.md)): the C files the program calls are linked into one shared library, loaded before the run and kept in `.kavach/tmp/c/` for the next one.
