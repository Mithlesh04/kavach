# 0213. Symbols beside the program

- **Status:** Proposed (for a maintainer's review: always, not only with `--debug`, as the game queue recommends)
- **Date:** 2026-12-09
- **Changes:** spec [10.5](../spec/10-modules-and-packages/05-command-line.md) ("Symbols for profilers and debuggers"); to-do step 7, item 3, part (14)

## Context

A game is tuned with a profiler (Superluminal, PIX, perf) and fixed with a debugger (Visual Studio, WinDbg, gdb). Both need to know which function and which line each machine instruction belongs to. `kavach build` wrote none of that: on Linux it stripped everything (`-s`), and on Windows it linked without `/DEBUG`. A profile of a Kavach program showed addresses, and a crash report could name a frame's function only from its own table (decision 0118), never the line.

There were two ways to give the symbols: (a) always, in a file beside the program; (b) only with a `--debug` flag.

## Decision

1. **Always, with no flag, in a file beside the program** (option a). Windows: `game.pdb` beside `game.exe`; Linux: `game.debug` beside `game`. Libraries (`kavach build --lib`) get one too. The executable keeps only the file's name, so it stays as small as before and runs the same code.
2. **Line tables only** (`emissionKind: LineTablesOnly`): each function's name and each instruction's line, inlined calls included. No types or variables yet.
3. **The LLVM backend writes them** (`compiler/backend/llvm/src/debug.rs`). While a function is written, a marker line says when the program line changes; a pass over the finished IR turns the markers into a `DISubprogram` for each function and a `!dbg` location on every instruction. A line from another file (a module's code) gets a `DILexicalBlockFile`. Functions are named as crash reports name them (`crash_stack::shown_name`), and the same pass renames their symbols from `kv_fn_<n>` to that name, since perf names functions from the symbol table, not the line tables; a name two functions share, or one the module already has (`main`, a runtime or C function), gets `.<n>`. LLVM writes CodeView on Windows and DWARF 4 on Linux, which every perf, gdb and binutils reads.
4. **The linker puts them beside the program** (`compiler/link/src/symbols.rs`):
   - Windows: `/DEBUG /PDB:<name>.pdb`, with `/OPT:REF /OPT:ICF /INCREMENTAL:NO`, which `/DEBUG` would otherwise turn off, so the program is not larger.
   - Linux: linked without `-s`, then `objcopy --only-keep-debug` writes `<name>.debug`, and `objcopy --strip-all --add-gnu-debuglink` strips the program as `-s` did, leaving a link to the file. `objcopy` comes with binutils, which `cc`'s linker needs anyway.
   - macOS: nothing yet (`dsymutil`).
5. **Cranelift later.** A Cranelift build gets the same symbol file, with symbol names but no lines.

## Measured

Linux build server (Docker, a debug build of Kavach, the LLVM backend), 2026-12-09: `kavach build` best of 3 and the program's run best of 5, in milliseconds; sizes in bytes. The benchmarks are `everyday/startup`, `loops/fib` and `loops/maps`.

| Program | Build before | Build after | Run before | Run after | Program before | Program after | Symbol file |
|---|---|---|---|---|---|---|---|
| startup | 3,311 | 3,465 | 3 | 1 | 817,240 | 817,344 | 14,630,808 |
| fib | 3,697 | 3,472 | 70 | 67 | 845,992 | 846,088 | 14,645,040 |
| maps | 3,649 | 3,994 | 175 | 200 | 907,448 | 907,544 | 14,662,392 |

The program grows by about 100 bytes (the `.gnu_debuglink` section), and its code is the same size. Build and run times move within the server's run-to-run noise (other jobs ran beside these). A second run, the old and new programs taking turns on one core, best of 15: `maps` 284 ms before and 225 ms after, `fib` 86.0 and 84.9 ms; their `.text` sections are byte-for-byte the same size. The symbol file is about 14.6 MB, nearly all of it the line tables of the run-time library's Rust standard library; a program's own lines add a few kilobytes. Windows was not measured (`/DEBUG` writes the PDB while linking).

## Consequences

- Profilers and debuggers name Kavach functions and lines with no setting, on Windows and Linux.
- Each build writes one more file, and `kavach build` takes a little longer: LLVM carries the metadata, and the linker or `objcopy` writes the symbol file.
- The debug information of the run-time library's Rust code (the standard library's line tables) goes into the symbol file too, so a profile also names the run-time functions.
- A program packed with `--compress` runs from a cache folder: on Linux a tool must be pointed at `game.debug` there.
- Shipping is unchanged: the symbol file isn't needed to run, so an app is shipped without it, or the developer keeps it to read crash dumps from players.

## Alternatives considered

- **Only with `--debug`** (option b): one more flag, and the profile of a normal build, which is the one that matters for speed, would have no names.
- **Debug information inside the executable:** simplest on Linux, but the program grows several times over, and Windows has no such form.
- **Full debug information (types and variables):** what a debugger needs to show values. It needs each KIR local's name and type carried to the backend, and much more metadata; it can come later on top of the same line tables.
- **DWARF 5:** smaller, but older gdb and binutils read it badly; DWARF 4 reads everywhere.
