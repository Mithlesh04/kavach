# Arena benchmarks

The proof [decision 0128](../../docs/decisions/0128-arenas-as-regions.md) asks for before `arena { }` becomes a real region: many small values made together and dropped together, in Kavach and in C++ (`g++ -O2`), once with C++'s normal allocator and once with `std::pmr::monotonic_buffer_resource`, the arena C++ offers.

| Benchmark | What it measures |
|---|---|
| `tokens` | 100,000 lines split into words (1.1 million of them), ten times over; each round's words are dropped together |
| `frames` | 100 frames, each collecting the hits of 100,000 particles into a temporary list of records, adding them up and dropping the list |
| `scratch` | A game frame's scratch memory, 200 frames: 20,000 bodies move through small `Vec2` records, are sorted by cell of a 64 × 64 grid (four temporary lists), touching pairs become a list of `Contact` records, bodies on screen a list of `Sprite` records, and a line of text is made |

The Kavach programs ([kavach/](kavach)) use a plain block, `{ }`: an `arena` doesn't make values faster yet. [cpp/](cpp) uses C++'s normal allocator, [cpp-pmr/](cpp-pmr) gives each round's values one `std::pmr::monotonic_buffer_resource`. [kavach-kept/](kavach-kept) does `scratch`'s work with no value made per frame (below). Every version prints the same total.

## Results

Measured 2026-11-18 at commit 5d7ec337 on [the machine](../README.md#the-machine) (WSL Ubuntu 24.04, g++ 13.3), best of 9 runs taken in turns, with the machine's load average about 2–3 (other sessions' builds had just ended). Milliseconds:

| Benchmark | Kavach `{ }` | C++ | C++ with `pmr` | Kavach against C++ `pmr` |
|---|---|---|---|---|
| `tokens` | 353 | 426 | 725 | 2.1× faster |
| `frames` | 44 | 163 | 151 | 3.4× faster |

Decision 0128's targets were an `arena` at least 2× faster than `{ }` and within 1.2× of C++ with `pmr`. Kavach's plain block already beats C++ with `pmr` on both, with no arena. An arena only saves the work of allocating and freeing: in `tokens`, the same lines without the split take 48 ms, so splitting costs about 330 ms for 11 million words, about 30 ns a word, and much of that is scanning and copying characters, which an arena can't save. A 2× gain over `{ }` is unlikely, so, as the decision provides, a maintainer chose again on 2026-11-18: `arena` stays the escape check and the wait for its tasks, with no region.

### Per-frame scratch memory

Measured 2026-12-09 on the round-8 stack (commit edb8e94c and this benchmark), on a Linux server: AMD EPYC 7452 (32 cores, 64 threads), Ubuntu 22.04 in Docker, g++ 11.4. Each program ran on one core, the same one for all three (`taskset -c 5`), best of 9 runs taken in turns. Other jobs kept the server's load average at 67–97, so single runs varied by up to 15%. The question, from [decision 0128](../../docs/decisions/0128-arenas-as-regions.md): is allocation over a third of a frame? [kavach-kept/scratch.kav](kavach-kept/scratch.kav) does the same work with no value made per frame: plain numbers instead of `Vec2` records, and every list kept across frames and written over, the contacts and sprites as lists of numbers instead of records. The difference in time is the most a region could save, since a region would still make the records. Milliseconds for 200 frames:

| `scratch` | Kavach, made per frame | Kavach, kept | C++ (`std::vector` per frame) |
|---|---|---|---|
| Best of 9, first round | 323 | 302 | 166 |
| Best of 9, second round | 279 | 273 | 153 |

Time in each step of the frame, from `time.monotonic_ns()` around each step (a quieter run, milliseconds over 200 frames):

| Step | Made per frame | Kept |
|---|---|---|
| Move (`Vec2` records) | 15 | 11 |
| Sort by cell (four lists) | 118 | 113 |
| Contacts | 57 | 57 |
| Draw list | 15 | 16 |
| Sums and text | 12 | 11 |

Allocation is 2–7% of the frame, far below a third, so decision 0128 stays as it is: `arena` gets no region. Most of the frame is the work itself. Kavach is 1.8× slower than C++ here, made per frame or kept, so the gap is not allocation either.

Found while measuring: in native code, writing an item of a list inside a list (`cells[c][k] = i`, `cells[c].push(i)`) copies the inner list each time, where the interpreter changes it in place, as spec [6.1](../../docs/spec/06-memory.md#61-level-1-automatic) says. A write costs about 300 ns into inner lists of 4 items and 36 µs into lists of 4,096 (a flat list's write: 5 ns). A first version of `scratch` kept a list per cell, and that copying took half its frame; the sort by cell avoids it. That is a bug to fix, not a reason for a region.

Run them (Linux or WSL): `sh scripts/run-benchmarks.sh "" benchmarks/arenas` times Kavach against `cpp/`; the `pmr` versions are built and timed the same way by hand: `g++ -O2 -o pmr_tokens cpp-pmr/tokens.cpp`, and `kavach-kept/scratch.kav` with `kavach build`.
