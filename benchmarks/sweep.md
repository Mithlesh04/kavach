# Every suite against C++, ranked

One run of every benchmark suite that has a C++ twin, Kavach against C++, ranked by how far Kavach is behind: the slowest ratio (Kavach's time over C++'s) first. It is step 2, item 4 of the [to-do](../docs/vision/todo.md): find the benchmarks furthest behind C++ and make them faster.

## How it was measured

- **Machine:** the Linux build server: AMD EPYC 7452 (32 cores, 64 threads), Ubuntu 22.04 in Docker, g++ 11.4 (`-O2`; `-O2 -fopenmp` for the all-core twins).
- **Kavach:** commit fcb884a12 (the round-9 stack), `kavach build` with LLVM, the compiler built with `--release`.
- **Runs:** `PIN=5 sh scripts/run-benchmarks.sh <kavach> benchmarks/<suite>`: best of 9 runs, Kavach and C++ in turns, whole processes, in ms.
- **Cores, like for like:** a row marked *1* ran both programs on the same one core (`taskset -c 5`, Kavach with `KAVACH_CORES=1`). A row marked *all* ran Kavach as built against the C++ twin written for all cores (`<name>_cores.cpp`), neither pinned.
- **Noise:** other jobs shared the server (load average 40–90), so single runs varied by up to 20%. Treat differences under about 10% as noise, and rows under 10 ms as process start, not work.
- **Left out:** `gpu` (the server has no GPU, only a software one), and the suites with no C++ twin (`json`, `http`, `agents`, `ai-writes`, `mistakes`). `ui` times its own frames, as its whole process also draws on the GPU, so its row is the program's own median frame in µs ([ui](ui/README.md#building-the-draw-lists)).

## The table

| # | Suite | Benchmark | Cores | Kavach | C++ | Kavach / C++ | Being worked on |
|---|---|---|---|---|---|---|---|
| 1 | ui | `frame` (µs a frame) | 1 | 2,666 | 1,393 | **1.91** | fixed below |
| 2 | arenas | `scratch` | 1 | 329 | 173 | **1.90** | fixed below |
| 3 | everyday | `startup` | 1 | 3 | 2 | 1.50 | process start: 1 ms |
| 4 | loops | `sizedmaps` | 1 | 170 | 123 | 1.38 | loops against C++ (step 2, item 3) |
| 5 | channels | `pipe` | 1 | 172 | 132 | 1.30 | task waits (spawn and wait cost) |
| 6 | arenas | `tokens` | 1 | 509 | 407 | 1.25 | |
| 7 | sizes | `index@millions` | 1 | 586 | 515 | 1.14 | CPU caches (step 2, item 8) |
| 8 | net | `clients` | 1 | 315 | 279 | 1.13 | network waits (step 2, item 5) |
| 9 | sizes | `index@tens-of-millions` | 1 | 1,802 | 1,619 | 1.11 | CPU caches |
| 10 | chains | `nestedchain` | 1 | 114 | 106 | 1.08 | LLVM's nested push |
| 11 | net | `pingpong` | 1 | 278 | 269 | 1.03 | network waits |
| 12 | loops | `floats` | 1 | 379 | 378 | 1.00 | one dependent chain: the machine's limit |
| 13 | sizes | `index@thousands` | 1 | 391 | 391 | 1.00 | |
| 14 | sizes | `sort@thousands` | 1 | 5 | 5 | 1.00 | |
| 15 | loops | `maps` | 1 | 158 | 170 | 0.93 | |
| 16 | bytes | `crc` | 1 | 161 | 181 | 0.89 | |
| 17 | everyday | `nested` | 1 | 303 | 354 | 0.86 | |
| 18 | math | `matmul` | all | 187 | 223 | 0.84 | |
| 19 | everyday | `branches` | 1 | 274 | 362 | 0.76 | |
| 20 | everyday | `copies` | 1 | 95 | 125 | 0.76 | |
| 21 | chains | `builderchain` | 1 | 23 | 31 | 0.74 | |
| 22 | everyday | `stacks` | 1 | 72 | 99 | 0.73 | |
| 23 | loops | `fib` | 1 | 107 | 149 | 0.72 | |
| 24 | math | `sum` | 1 | 716 | 1,092 | 0.66 | |
| 25 | sizes | `index@hundreds-of-millions` | 1 | 2,352 | 3,792 | 0.62 | |
| 26 | math | `matmul` | 1 | 1,234 | 2,065 | 0.60 | |
| 27 | sizes | `sort@hundreds-of-millions` | all | 2,741 | 4,609 | 0.59 | |
| 28 | everyday | `callbacks` | 1 | 169 | 311 | 0.54 | |
| 29 | loops | `loop` | all | 125 | 241 | 0.52 | |
| 30 | sizes | `sort@tens-of-millions` | all | 234 | 462 | 0.51 | |
| 31 | math | `dot` | 1 | 477 | 945 | 0.50 | |
| 32 | math | `scale` | 1 | 577 | 1,201 | 0.48 | |
| 33 | loops | `loop` | 1 | 786 | 1,635 | 0.48 | |
| 34 | loops | `matrix` | 1 | 18 | 39 | 0.46 | |
| 35 | math | `roots` | 1 | 632 | 1,441 | 0.44 | |
| 36 | chains | `datachain` | 1 | 93 | 214 | 0.43 | |
| 37 | loops | `sort` | all | 93 | 215 | 0.43 | |
| 38 | loops | `text` | 1 | 66 | 153 | 0.43 | |
| 39 | tasks | `parallel-map` | 1 | 3,814 | 8,881 | 0.43 | |
| 40 | sizes | `sort@millions` | all | 37 | 86 | 0.43 | |
| 41 | loops | `lists` | 1 | 188 | 456 | 0.41 | |
| 42 | lookups | `index` | 1 | 492 | 1,231 | 0.40 | |
| 43 | sizes | `sort@millions` | 1 | 42 | 108 | 0.39 | |
| 44 | loops | `lists` | all | 148 | 400 | 0.37 | |
| 45 | lookups | `dict` | 1 | 489 | 1,317 | 0.37 | |
| 46 | loops | `records` | 1 | 138 | 380 | 0.36 | |
| 47 | sizes | `sort@hundreds-of-millions` | 1 | 3,820 | 12,511 | 0.31 | |
| 48 | sizes | `sort@tens-of-millions` | 1 | 327 | 1,167 | 0.28 | |
| 49 | loops | `sort` | 1 | 118 | 515 | 0.23 | |
| 50 | arenas | `frames` | 1 | 44 | 218 | 0.20 | |
| 51 | loops | `closures` | 1 | 80 | 462 | 0.17 | |
| 52 | sizes | `sort@thousands` | all | 2 | 46 | 0.04 | C++'s OpenMP start |
| 53 | everyday | `alloc` | 1 | 4 | 374 | 0.01 | measures no work in Kavach ([everyday](everyday/README.md#results)) |

Kavach is behind C++ on 11 of 53 rows, and by more than 10% on 9. Of those, only `ui`, `scratch`, `startup` and `tokens` were not already someone's work; `startup` is 1 ms of process start, so the two worst, `ui` and `scratch`, were made faster.

## The two worst, made faster

Both measured before and after side by side, in turns, pinned to one core (best of 9 for `scratch`, of 7 for `ui`'s median frame), the same day as the table but with other load on the server, so compare within a row. `ui`'s frames varied most: within each of the 7 rounds the new build was 1.25 to 2.0 times as fast as the old, and 1.0 to 2.4 times C++'s time.

| Benchmark | Before | After | C++ | Kavach / C++ before → after |
|---|---|---|---|---|
| arenas `scratch` (ms) | 221 | 144 | 133 | 1.66 → 1.08 |
| ui `frame` (µs a frame) | 3,866 | 1,950 | 1,797 | 2.15 → 1.09 |

- **`scratch`: `Int(f)` is cut in line.** Converting a `Float` to a whole number called the runtime every time (`kv_float_to_int`), twice per body per frame to find its grid cell. LLVM can keep nothing in registers across such a call. Now the conversion is LLVM's `fptosi` after one check that the value fits, and only a value that doesn't fit calls the runtime, which panics (`compiler/backend/llvm/src/ops.rs`). Found on the way: the runtime let the float 2⁶³ through as `Int` (it became -2⁶³), as `hi as f64` rounds up to 2⁶³; now it panics, as the interpreter does (`runtime/native/src/rt.rs`, test `tests/conformance/02-types/a-float-at-two-to-the-63-does-not-fit-int.kav`).
- **`ui`: a field of a constant record of numbers is its number.** `const dark = Colour(r: 0.1, g: 0.1, b: 0.12)` is kept once per thread (spec 1.13), and each read of it, `dark.r` too, was two runtime calls and a reference count: six per glyph, some 135,000 a frame. Now `dark.r` is `0.1` where it is written, with no read of the constant (`compiler/lower/src/lower_consts.rs`). A read of the whole record is kept as before: made fresh at each read instead, the frame got twice as slow, as each read then allocated.

`tokens` (1.25×) was left here, and made faster in the second round below.

## The second round (2026-12-10)

The rows still behind C++, and the map benchmarks short of 2× C++, taken in order. Same server and way of timing, with the build before (the round-10 stack, with the huge pages and inline lookups of [benchmarks/loops](loops/README.md#on-a-linux-server-2026-12-09)) and after in turns with C++: best of 9 in each of two rounds (both shown), *1* pinned to one core (`taskset -c 41`, `KAVACH_CORES=1`), *all* unpinned. The server's load was 35 to 50.

| Benchmark | Cores | Before ms | After ms | C++ ms | Kavach / C++ before → after |
|---|---|---|---|---|---|
| loops `sizedmaps` | 1 | 91, 91 | 81, 78 | 127, 132 | 0.72 → 0.64, 0.69 → 0.60 |
| loops `sizedmaps` | all | 100, 97 | 84, 93 | 128, 135 | 0.78 → 0.66, 0.72 → 0.69 |
| loops `maps` | 1 | 79, 88 | 71, 72 | 159, 171 | 0.50 → 0.44, 0.51 → 0.42 |
| loops `maps` | all | 111, 98 | 87, 85 | 159, 168 | 0.70 → 0.55, 0.58 → 0.50 |
| arenas `tokens` | 1 | 316, 330 | 202, 211 | 266, 274 | 1.19 → 0.76, 1.20 → 0.77 |
| arenas `tokens` | all | 316, 326 | 208, 214 | 274, 274 | 1.16 → 0.76, 1.19 → 0.78 |
| everyday `startup` | 1 | 3.8 | 3.3 | 2.6 | 1.50 → 1.30 |
| everyday `startup` | all | 3.2 | 2.7 | 2.1 | 1.56 → 1.30 |

- **`m[k] = v` in generated code.** An insert with an integer key and a plain value was a runtime call each. Now generated code finds the key's bucket through the table's view, as lookups do, and writes a new key into its bucket, its entry number and the end of the entries, while the map is held once, the entries have room, the index stays half empty and the map's limit isn't reached; anything else calls the runtime as before (`compiler/backend/llvm/src/maps.rs`). For that the entries are a buffer whose address, length and room sit at fixed offsets after the view (`runtime/native/src/table/entries.rs`), and the table is found from the map's object by an offset asked once per function (`kv_map_table_at`), not by a call per key: the map may change in the loop, so such a call can't leave it. Tests: `an_integer_key_is_looked_up_in_the_loop_itself` (IR), `tests/conformance/06-memory/integer-keys-set-in-a-loop-keep-every-entry.kav` (both engines: growth, values set again, order, a copy, a full map's panic).
- **`tokens`: a written separator makes no text.** `line.split(" ")` made a text object for `" "` each line, and the runtime copied it into a `String` again. Now a separator written in the program goes to the runtime as its bytes (`kv_str_split_text`), and the runtime reads any separator where it is (`runtime/native/src/rt_text.rs`). Test: `a_written_separator_makes_no_text_object` (IR).
- **`startup`: a program that makes little touches no huge page.** The first write to a huge page clears all 2 MB of it: 0.3 to 1 ms each on this server, twice at the start (the first region of small blocks, and the program thread's first block of objects). Now the first of each is under 2 MB and not asked for on huge pages; the blocks after it are (`runtime/native/src/pool.rs`, `small_blocks.rs`). Test: `only_a_pools_later_blocks_are_huge`. What is left (0.7 ms against C) is starting the signal thread and the program's thread.
- **Not changed:** `index@millions` was 0.93 to 0.94× C++ in every run of this round, so its 1.14 was the first sweep's noise. `nestedchain` stays 1.13 to 1.19×: building its rows alone is 1.17 to 1.20× C++, with the same page faults (19,700), and the chain itself costs what C++'s loop does; finding where the rows lose time needs a profiler, which the server's containers don't have. `fib` is 0.83×.
