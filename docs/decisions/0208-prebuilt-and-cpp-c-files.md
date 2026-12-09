# 0208. A package's prebuilt libraries and C++

- **Status:** Accepted (the coordinator chose, 2026-12-09, from the game engine's queue entries T-G-21 to T-G-23; points marked "for a maintainer's review" in spec 10.7 are open to change)
- **Date:** 2026-12-09
- **Changes:** spec [10.7](../spec/10-modules-and-packages/07-interop.md#c-files-in-a-package), [10.11](../spec/10-modules-and-packages/11-settings-reference.md#kavachtoml); extends [decision 0182](0182-packages-carry-c-sources.md), whose point 7 left these for later

## Context

[Decision 0182](0182-packages-carry-c-sources.md) lets a package carry C files, which the build compiles. It left for later: a compiled library per system, C++ files, include folders, flags per file, and C variables under `kavach run --native` on Windows. Its rule was to wait for a package that needs each.

A game engine in Kavach needs two C++ libraries: the Jolt physics engine, through JoltC, its C API, and WebRTC's echo canceller (AEC3). Both are large and have their own build systems. A maintainer chose on 2026-12-08 to take a prebuilt library per system first, the smaller form, then the rest of 0182's list. The queue's last entry (T-G-23) recommended waiting with flags per file and Windows C variables, as no package needs them yet; the coordinator asked for them to be built with the rest, so 0182's list is done.

## Decision

1. **`[c] libraries`** maps a system, `<processor>-<system>` as `kavach version` names it (`x86_64-windows`, `aarch64-macos`), to a static library the package carries: a `.lib` on Windows, a `.a` elsewhere, inside the package's folder. One file per system.
2. **The build links the library for the system it builds on**, wherever the package's C files are linked: `kavach build`, `build --lib`, `kavach test`'s native program, and `run --native`'s shared library. On Linux and macOS that shared library is linked with `-u` for each function the program calls, so they come out of the static library. A system the table lacks is an error when linking, naming the system: `kavach check` and the interpreter need no library.
3. **`cpp = true`** links the C++ runtime, for a library written in C++ behind C functions: `libcpmt` (MSVC's static one, which `/MT` goes with) on Windows, `libstdc++` on Linux, `libc++` on macOS. It is a key of its own, not implied by a prebuilt library, because a C library needs no C++ runtime.
4. **C++ files in `sources`**: `.cpp` and `.cc`, compiled as C++17: by `cl.exe` with `/TP /EHsc /std:c++17` on Windows, elsewhere by `CXX`, then `c++`, `clang++` and `zig c++`, the first that runs, with `-std=c++17` and the C files' flags. A package with one links the C++ runtime without saying `cpp`. The program calls the C functions they declare (`extern "C"`).
5. **`[c] includes`** lists folders inside the package, given to every file of it as `-I` (`/I`). Every file in them, and in the folders inside them, is part of each object's hash, so a changed header compiles the package again: 0182's consequence that a header in another folder needs the C file touched no longer holds.
6. **`[c] flags`** maps a file of `sources` to more flags, passed as written after the build's own, so they win, and part of the object's hash. They are not per system: a package that builds with MSVC and the others writes flags both take, as `-DNAME`.
7. **C variables under `kavach run --native` on Windows**: its shared library exports the variables the program reads, as data (`/EXPORT:name,DATA`), beside the functions it calls. Elsewhere it exports them already; with a static library, `-u` takes them out of it too.

## Consequences

- JoltC and AEC3 can be packages: each ships its libraries, built once with its own build system, and a Kavach program links them with nothing more installed than `kavach build` needs.
- A package's author builds a library for each system it supports, with `/MT` on Windows and `-fPIC` elsewhere, and rebuilds it for each release of the library.
- A big include folder is read on every build, to hash it; reading is fast next to compiling.
- On Linux and macOS the C++ runtime is the system's shared library: a program needs `libstdc++.so.6` on Linux, which every desktop has.

## Alternatives considered

- **The C++ runtime always linked when any library is prebuilt:** no `cpp` key, but every C library would pull in a C++ runtime it doesn't need.
- **Several files per system:** a list instead of one path. Merging archives is one command, so one path is enough until a package needs more.
- **Shared libraries (`.dll`, `.so`) in the table:** they would have to ship beside the program. Static libraries make one file, as Kavach programs are.
- **Flags per system (`flags = { "x86_64-windows" = { … } }`):** a second level for a need nobody has shown. Defines cover most uses on every compiler.
- **Linking `libstdc++` statically on Linux:** no dependency on the system's copy, but `libstdc++.a` is not always built position-independent, which a program (PIE) and `run --native`'s shared library need.
