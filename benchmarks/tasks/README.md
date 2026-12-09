# benchmarks/tasks

Tasks that only compute, run one by one and with `parallel_map` ([spec 9](../../docs/spec/09-concurrency/README.md), [decision 0020](../../docs/decisions/0020-tasks-take-turns.md)). In a program built by `kavach build`, a new task computes ahead on its own core, on its own copies of its values, and waits for its turn only before its first visible effect, so the output is the same as when tasks take turns.

| File | What it measures |
|---|---|
| [kavach/parallel-map.kav](kavach/parallel-map.kav) | Eight sums of 150 million rounds each: `map`, then `parallel_map` |
| [cpp/parallel-map.cpp](cpp/parallel-map.cpp) | The same in C++: one by one, then a `std::thread` per sum |
| [kavach/shared.kav](kavach/shared.kav) | What `Shared.get` and `update` cost ([spec 6.2](../../docs/spec/06-memory.md#62-level-2-shared-state)), against a plain variable doing the same work: on one task, beside busy `spawn cores` workers, and from many workers at once |
| [kavach/file-reads.kav](kavach/file-reads.kav) | 2,000 small files read with `fs.read_bytes`: one by one, then a task per file ([spec 9.7](../../docs/spec/09-concurrency/07-taking-turns.md)) |
| [kavach/spawn-wait.kav](kavach/spawn-wait.kav) | What starting a task and waiting for it costs: 100,000 tasks that do nothing, one at a time, then 2,000 (or 1,000) at once |

## Results

Measured 2026-11-10 at commit 6654f22 with the remainder change below (WSL Ubuntu 24.04, g++ 13 `-O2`, i7-13700HX: 24 threads, 8 fast cores and 8 slower ones, [the machine](../README.md#the-machine)). `kavach build` (LLVM backend). Each program prints its own times; three rounds of three runs, Kavach and C++ in turns, the best of all nine. The machine was busy, as on the earlier measurements of the day, so compare the two columns, not the numbers with older ones.

**One core or all cores.** `parallel_map` runs a thread per sum in both languages: eight threads each, like for like. "One by one" is one core in both languages now: `work`'s loop has no `on cores` ([spec 4.9](../../docs/spec/04-control-flow.md#49-where-a-loop-runs)). When this table was measured, before [decision 0126](../../docs/decisions/0126-loops-on-one-core-unless-on-cores.md), Kavach spread each sum over all cores by itself, against C++ on one: 164 ms against 4261. That pair was not like for like, so the row waits for a new run (*to measure*).

| Way | Kavach ms | C++ ms |
|---|---|---|
| `map` (one by one) | to measure | 4261 |
| `parallel_map` | 210 | 554 |

The best of each round, Kavach and C++: `parallel_map` 231 and 568, 210 and 554, 218 and 741.

With `parallel_map`, a thread per sum in both, Kavach is 2.6× faster than C++. Each sum is `total = (total + i * seed) % 1_000_000_007`, and C++ waits for a division in every round, since each round needs the remainder of the round before. Kavach, where `total` is known to lie between 0 and 1,000,000,006 and `i * seed` is never negative, works out `total + (i * seed) % 1_000_000_007` instead, less 1,000,000,007 when it reaches that: the same number, but the division no longer waits for the round before, which only waits for an add and a compare (`compiler/kir/src/ranges/arith.rs`). That makes the loop a sum taken by a remainder, which [decision 0031](../../docs/decisions/0031-loops-on-all-cores.md) spread over all cores when this was measured: so in Kavach "one by one" meant one sum after another, each spread over every core, while C++'s one by one was one thread. Now each sum stays on its thread's core unless the loop is written `on cores`. With `parallel_map` both use a thread per sum; there, when several sums run at once, each stays on its own thread instead of waiting for the pool (`runtime/native/src/rt_par.rs`). The copy of the loop this needs, without overflow checks and run while the seed is between 0 and 2³¹, comes from `compiler/kir/src/version.rs`. Before these changes (2026-11-09), Kavach was about 4% slower than C++.

**Found while measuring:** from [decision 0069](../../docs/decisions/0069-each-task-chooses-how-it-runs.md) on, a plain `spawn` is a coroutine, and `parallel_map` started its tasks the same way, so all eight sums ran on one core: 3,666–3,904 ms, no faster than one by one. Its tasks are now threads, as `spawn thread` makes, which compute ahead on cores of their own until their first effect ([decision 0048](../../docs/decisions/0048-tasks-as-coroutines-per-core.md) kept `parallel_map` on all cores); a unit test in `compiler/kir/src/lower_tasks/parallel_map.rs` checks it.

## Results: `Shared`

Measured 2026-12-08 on branch `ui-32` (`kavach 0.2.0`, commit 1afa37bb, the branch with this benchmark added) on the build server: AMD EPYC 7452, 32 cores with 2 threads each, Linux 6.8, in Docker. The server is **shared**: other jobs ran at the same time, so the spread is wide. Release build of `kavach`; `kavach build` with LLVM, and with Cranelift (`KAVACH_BACKEND=cranelift`). Each row is the median of 5 runs, with the lowest and highest in brackets: nanoseconds per round. Cores are fixed with `taskset` (CPUs 4 to 19). A round is one `update` (or `get`) whose function does one step, `(v * 31 + i) % 1_000_000_007`; the plain rows do the same step on a local variable. Rounds: 20 million natively, 2 million in the interpreter.

**One task, nothing else running** (1 core):

| Case | LLVM ns | Cranelift ns | Interpreter ns |
|---|---|---|---|
| plain update | 3.70 [3.64–4.14] | 4.15 [3.96–4.23] | 2,195 [1,419–2,510] |
| `Shared.update` | 151 [133–183] | 144 [125–195] | 3,510 [2,388–3,985] |
| plain read | 3.71 [3.65–3.81] | 4.09 [3.96–4.27] | 2,493 [1,516–2,530] |
| `Shared.get` | 32.8 [27.1–39.5] | 34.5 [33.5–49.2] | 2,626 [2,108–3,038] |

**The main task, beside `spawn cores` workers that only compute** (LLVM; they outlasted the main task in every run). One task on 4, 8 or 16 cores without workers gave the same as on 1 core (`update` 127–156, `get` 28–35):

| Cores (workers) | plain update | `Shared.update` | `Shared.get` |
|---|---|---|---|
| 4 (3) | 3.83 [3.67–4.40] | 142 [121–182] | 29.0 [26.3–44.1] |
| 8 (7) | 5.21 [3.71–6.66] | 135 [122–147] | 27.7 [26.0–39.8] |
| 16 (15) | 5.29 [3.61–10.6] | 147 [120–173] | 26.6 [25.9–40.1] |

**Every worker at once** (LLVM): the time per round each worker sees, all on one `Shared`, each on its own, or on a plain variable:

| Cores (workers) | one `Shared`: update | one `Shared`: get | a `Shared` each: update | plain update |
|---|---|---|---|---|
| 4 (3) | 496 [381–629] | 189 [128–238] | 161 [121–188] | 4.75 [3.61–7.74] |
| 8 (7) | 1,813 [1,429–2,003] | 579 [471–697] | 327 [269–402] | 5.19 [3.87–5.94] |
| 16 (15) | 7,934 [6,592–8,394] | 2,015 [1,722–2,326] | 278 [197–463] | 8.95 [6.28–11.9] |

**What the numbers say:**

- On one task, natively, an `update` costs about 125–150 ns more than the same step on a plain variable, and a `get` about 25–30 ns. LLVM and Cranelift are the same: the time is in the run-time library (`runtime/native/src/send/`), not in the compiled code. Busy workers on other cores don't change it.
- In the interpreter, every round costs microseconds anyway: `Shared` adds about a fifth to a half, inside a wide spread.
- An `update` is far more than its lock (one compare-and-swap and one store, a few ns uncontended). By reading the code, not measured one by one: each `update` makes a closure for its function, takes the object's `RefCell` borrow, joins and leaves a thread-local list of held cells (an `Arc` clone and a `Vec` push and search), marks the task as holding a lock (`tasks::hold`), and arms the crossed-update check. A profile would show which of these weighs most.
- Workers with a `Shared` each don't contend for one lock, yet an update still costs 2× more on 8 cores than on 1. Something in that path is shared between cores: the cells themselves, made one after another and so next to each other in memory (found 2026-12-09, below).
- Many workers on one `Shared` spin for its lock: 0.5 µs a round with 3, 8 µs with 15. A program that updates one value from every core in a tight loop is slow, as with any lock.
- Part 2, the share of a UI frame (to-do 31's frame), waits for 31. For scale: at 60 frames a second a frame is 16.7 ms, so 1,000 `update`s in one frame take about 0.15 ms (0.9%), and 1,000 `get`s about 0.03 ms.

## Results: a `Shared` each, on cache lines of their own

Measured 2026-12-09 on branch `sp-cache` (base commit fcb884a12) on the build server: AMD EPYC 7452 in Docker, the server **busy** (load 50 to 90 on 64 threads). Release build of `kavach`, `kavach build` with LLVM. `shared.kav` with 5 million rounds, the "a `Shared` each: update" line; the runtime as it was and with the change built from one checkout, run in turns (ten runs each, `taskset -c 40-47` for 7 workers): median nanoseconds per round, lowest and highest in brackets.

| Workers (cores) | before | after |
|---|---|---|
| 1 (2) | 157 [119–187] | 151 [121–164] |
| 7 (8) | 309 [230–453] | 187 [172–275] |

**What changed:** each task's `Shared(0)` cell was made one after another, so two or three cells shared a 64-byte cache line, and every `update` on one core took that line from the cores updating its neighbours (false sharing). A cell now has 128 bytes to itself, aligned to them (`#[repr(align(128))]` on `SharedCell`, `runtime/native/src/send/shared.rs`; 128 as the processor fetches lines in pairs): 7 workers now pay about what one does, 40% less than before. Each cell takes 256 bytes with its `Arc` counts, against 48 before; programs make few cells. Test: `cells_made_together_share_no_cache_line` (`runtime/native/src/send/lock_tests.rs`). There is no C++ twin: C++ has no `Shared`, and what such a cell costs depends on how a C++ program lays out its own.

## Results: many small files

Measured 2026-12-09 on branch `g-47` (base commit b33430a9f) on the build server: AMD EPYC 7452 in Docker, pinned to 8 CPUs (`taskset -c 40-47`), the server shared with other jobs. Release build of `kavach`; `kavach build` with LLVM. 2,000 files of 4 KB each, in the page cache. Five runs of five rounds; medians in milliseconds, lowest and highest in brackets.

| Way | ms |
|---|---|
| One by one, before the program has spawned a task | 30 [30–31] |
| One by one, once tasks exist | 90 [69–102] |
| A task per file (rounds 2–5) | 73 [71–77] |
| 2,000 tasks that read nothing, for scale | 65 [62–67] |

In the interpreter: one by one 72–126 ms, a task per file 358–471 ms.

**What the numbers say:**

- Before any task exists, a file call runs where it is made: about 15 µs a file. Once tasks exist, each call goes to the pool of file threads and back: about 45 µs. The two thread wake-ups cost more than the read.
- A task per file costs about what 2,000 empty tasks cost: the reads add 6–8 ms. The worker spends its time starting and joining tasks, so the pool's four threads keep up and calls never queue.
- So batching calls on the pool changes nothing here. It was tried (to-do step 7 item 3, task T-G-47): a pool thread took up to 32 queued calls and woke their tasks together. Task per file stayed at 73 ms and one by one at 89 ms, against 73.5 and 91 without it, so it was not kept. What would help is a cheaper task start and join, and a cheaper hand-off to the pool and back: both were done next ([below](#results-starting-and-waiting-for-tasks)).

## Results: starting and waiting for tasks

Measured 2026-12-09 on branch `sp-spawn` (base commit cd3cad4b7) on the build server: AMD EPYC 7452 in Docker, shared with other jobs. Release build of `kavach`; `kavach build` with LLVM. One core is `taskset -c 40`; all cores are 8 CPUs, `taskset -c 40-47`. Three runs of five rounds (`spawn-wait.kav 100000 2000 5`, `file-reads.kav 2000 4096 5`); medians of rounds 1–4, which skip the first round's new stacks. Each spawn-wait cell is nanoseconds per task; file-reads cells are milliseconds for 2,000 files.

| Case | 1 core before | 1 core after | 8 cores before | 8 cores after |
|---|---|---|---|---|
| `spawn` and `.wait()`, one at a time | 4,000 | 1,430 | 2,820 | 1,410 |
| 2,000 tasks at once, then each waited for | 47,000 | 1,500 | 33,400 | 1,430 |
| Files one by one, once tasks exist | 78 | 62 | 95 | 47 |
| A task per file | 150 | 43 | 76 | 12 |

One by one before any task exists (a file call where it is made) stays 32 ms. 1,000 tasks at once cost 1,200 ns each after.

**Where the time went** (profiled with `perf` and `strace` on the server's host):

- **New stacks.** A task's coroutine takes a stack kept from an ended task, and a host kept 16. With 2,000 tasks alive, 1,984 got a new 512 MB reservation each: `mmap`, `mprotect`, `madvise`, page faults for the stack and its page tables, then `munmap`. That was 30–45 µs a task. A host now keeps up to 4,096 stacks, those that stayed within 64 KB (`runtime/native/src/rt_coroutines/stacks.rs`). It never keeps more than it had tasks at once, as stacks come back only from tasks that ended.
- **Looking at a stack's depth.** Half of a spawn and its wait was in the kernel, for its one system call: `mincore`, which tells whether a stack grew too deep to keep. A stack grows only by the system mapping a page for it, about a microsecond each, so it is now looked at only once tasks have run 10 µs on it since the last look. That halved the one-at-a-time cost.
- **The coroutine table** hashed task ids with SipHash; it uses the runtime's fast hash now. A small part.
- **The file pool.** A call made two wake-ups: the pool's thread, then the task's. Where more than one core runs the program, a pool thread now spins up to 50 µs for the next call before it sleeps, and a task with nothing else ready spins up to 50 µs for its call's result, as threads already spin for their turn (`runtime/core/src/tasks/blocking.rs`). On one core nothing spins, and the gain there comes from the stacks and from no longer signalling a pool thread that isn't asleep.

