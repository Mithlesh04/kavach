# benchmarks/net

How fast a task waiting for the network wakes ([spec 14.10](../../docs/spec/14-standard-library/README.md), [decision 0046](../../docs/decisions/0046-io-event-loop-through-mio.md)): two tasks pass 8 bytes back and forth 10,000 times over TCP on this machine. Each round trip waits for the network twice, so the time is mostly waking up.

| File | What it is |
|---|---|
| [kavach/pingpong.kav](kavach/pingpong.kav) | A spawned server task echoes what a client task sends |
| [cpp/pingpong.cpp](cpp/pingpong.cpp) | The same with blocking sockets and two threads, as most C++ programs write it |
| [python/pingpong.py](python/pingpong.py) | The same with blocking sockets and a thread |
| [kavach/clients.kav](kavach/clients.kav) | An echo server with 100 clients at once, 100 round trips each: a task per connection |
| [kavach/clients_cores.kav](kavach/clients_cores.kav) | `clients` with `spawn cores`: the tasks spread over a worker per core, as Go's goroutines do |
| [cpp/clients.cpp](cpp/clients.cpp) | The same with a thread per connection on both sides, blocking sockets |
| [python/clients.py](python/clients.py) | The same with Python threads |
| [go/pingpong/main.go](go/pingpong/main.go) | `pingpong` with goroutines and Go's `net`, which waits on the completion port on Windows |
| [go/clients/main.go](go/clients/main.go) | `clients` with a goroutine per connection on both sides |

Run them (Linux or WSL):

```
sh scripts/run-benchmarks.sh "" benchmarks/net
```

The Go programs build with `go build ./pingpong` and `go build ./clients` in `go/`.

## Results

**Now:** measured 2026-11-09 at commit ac2657be (`kavach --version`; [the machine](../README.md#the-machine)), in three rounds of best of 9 (Python: best of 3) one after another; each figure is the best of the three rounds, in ms. Linux is WSL Ubuntu 24.04 through `scripts/run-benchmarks.sh`; there is no C++ build on Windows.

| Benchmark | Linux: Kavach | Linux: C++ | Linux: Python | Windows: Kavach | Windows: Python |
|---|---|---|---|---|---|
| `pingpong` | 57 | 345 | 423 | 285 | 442 |
| `clients` (100 clients × 100 trips) | 135 | 42 | 1,099 | 305 | 353 |

Kavach's time over C++'s on Linux in each round: `pingpong` 0.17, 0.16, 0.15; `clients` 2.73, 2.71, 3.21. With a plain `spawn` per connection, as `clients.kav` writes it, the 100 clients' tasks share one core, and C++ uses all of them; `spawn cores` and the C++ program on one core are compared below. The tables below show how it got here.

Measured 2026-11-03, i7-13700HX, in ms. Linux is WSL Ubuntu 24.04, g++ 13 `-O2`, Python 3.12; Windows is Windows 11 on the same machine.

| Way | Linux | Windows |
|---|---|---|
| Kavach, trying again after a 1–8 ms sleep (before) | 11,900 | 156,000 |
| Kavach, woken by a poller thread (first try) | 1,150 | 640 |
| Kavach, waiting on the readiness queue itself | 430 | 600 |
| **Kavach, waking only the next task, which spins a moment first** | **110** | **470** |
| C++, blocking sockets | 300 | |
| Python, blocking sockets | 448 | 390 |

**What the numbers say:** before, every wait slept at least 1 ms, and on Windows a 1 ms sleep lasts a whole 15.6 ms timer tick. Now a waiting task sleeps until the system says its socket is ready. With a poller thread of its own, each wake-up went through three threads; with the scheduler's thread waiting on the queue itself, it goes through one switch, as in C++. Then the turn passing between tasks (decision 0020) got cheaper: only the next task's thread is woken, and a thread whose turn may come spins for up to 50 µs before it sleeps (at most 4 threads at once), so it sees its turn in well under a microsecond (`runtime/core/src/tasks/turns.rs`). On Linux, Kavach is now 2.8× faster than C++ with blocking sockets: the kernel puts C++'s reader to sleep and wakes it on every trip. On Windows each socket call costs more, and Kavach makes about twice as many as a blocking read (a try that would block, then the readiness queue), so there it is a little slower than Python.

### Linux build server: system calls a round trip (2026-12-10)

Measured on the 64-thread Linux build server, in a Docker container, with other jobs running beside it. *Before* is Kavach at fcb884a12, *now* adds one change (`runtime/core/src/tasks/io.rs`). Each figure is the best of 9 runs, in ms, as a range over 5 rounds run one after another, the programs in turns; g++ 13 `-O2`. *One core:* pinned with `taskset -c 5`, Kavach with `KAVACH_CORES=1`. *All cores:* nothing pinned. A Kavach program that does nothing takes 2–3 ms.

| Program | One core: before | One core: now | One core: C++ | All cores: before | All cores: now | All cores: C++ |
|---|---|---|---|---|---|---|
| `pingpong` | 243–251 | 234–240 | 237–242 | 197–202 | 184–197 | 175–252 |
| `clients` (100 × 100 trips) | 291–311 | 288–300 | 243–290 | | | 24–28 |
| `clients_cores` (100 × 100 trips) | | | | 84–94 | 81–88 | 24–28 |

Counted with a wrapper around the C library's calls (no `strace` or `perf` in the container), `pingpong` on one core made 10 system calls a round trip: 2 `send`, 4 `recv` (2 of them found nothing), 2 `epoll_wait` and 2 `futex`. C++ makes 4 (2 `read`, 2 `write`) but blocks in each read, so the kernel switches threads about 15,000 times; Kavach's tasks switch with none. The `futex` calls were the scheduler's `notify_all` after each wake-up, a system call even when no thread waits. With one worker, the thread that waits on the readiness queue is the scheduler's own and is awake, so it now skips it: 8 calls a round trip, about 4% faster on one core.

Skipping the read that would find nothing, after a short read had emptied the socket (as Tokio does), took the count to 6 and `clients` to C++'s 4, but changed the times by no more than the spread of the rounds, as on 2026-11-05 below, and two unit tests of the model call's token server sometimes timed out with it, a lost wake-up not yet understood. It was not kept then; [a later section](#linux-build-server-connecting-empty-reads-and-workers-2026-12-10) found the race and keeps it. What is left is the kernel's own work: the system time of `pingpong` is 0.15 s of its 0.19 s, nearly all of it in `send` and `recv`. On all cores, `clients_cores` stayed about 3.3× behind C++; the next section found why.

### Linux build server: the table of open files (2026-12-10)

Why `clients_cores` was 3.3× behind C++ on all cores was not waking workers on other cores: per round trip it made 4 `recv`, 2 `send`, 1.4 `epoll_wait` and no `futex` at all (counted with `strace -f -c`, 100 clients × 1,000 trips, less the same with 1 trip). Most of its time went before the first round trip. With 100 clients and one round trip each, Kavach took 58–71 ms on 64 workers, 22 on 8, against C++'s 11; and timed inside the program, `net.listen` alone took 30–36 ms on 64 workers, 0.2 ms on 8.

The cause is Linux's table of a process's open files. It starts with room for 64 and doubles as it fills, and when several threads share it, each growth waits until every core has passed a quiet point (`synchronize_rcu`): `strace` showed one `epoll_create1` taking 15.8 ms and one `fcntl` 9.4 ms. Each of the 64 workers has a readiness queue of three files (the queue, a copy of it for registering, a wake-up), so a program's first socket crossed 64 and 128 at once, and its connections crossed them again with fewer workers. Now native code grows the table to 1,024 places before its first thread starts (`room_for_files` in `runtime/native/src/lib.rs`), when no wait is needed; past 1,024 it grows as before, one wait per doubling.

*Before* is Kavach at d69303d73 (the section above), *now* adds this change. Same method as above: best of 9 runs in ms, as a range over 5 rounds, the programs in turns; *one core* is `taskset -c 5` with `KAVACH_CORES=1` for Kavach, *all cores* nothing pinned (64 workers, C++ 200 threads). The server was busier than above: load 46–50 on 64 threads.

| Program | One core: before | One core: now | One core: C++ | All cores: before | All cores: now | All cores: C++ |
|---|---|---|---|---|---|---|
| `pingpong` | 198–249 | 201–247 | 200–242 | 199–225 | 195–202 | 197–237 |
| `clients` (100 × 100 trips) | 286–318 | 213–277 | 232–293 | 262–298 | 215–308 | 29–31 |
| `clients_cores` (100 × 100 trips) | 260–319 | 227–276 | 242–293 | 100–109 | 54–73 | 26–31 |

`clients` gains on one core too: its 100 connections' helper threads share the table. On all cores, `clients_cores` is now about 2× behind C++, from three costs: the 2 `recv` a round trip that find nothing and the `epoll_wait` (C++'s blocking reads make neither), a helper thread for each `net.connect`, and starting 63 worker threads (a program that only spawns one `spawn cores` task takes 7 ms on 64 workers, 2–3 ms on 8). With 1,000 trips per client, Kavach took 310 ms against C++'s 203 on 64 cores, and was level with it on 8 (559 against 572).

### Linux build server: connecting, empty reads and workers (2026-12-10)

Three of the costs above, removed. *Before* is Kavach at 6ecda13e1 (the section above), *now* adds:

- **No helper thread for `net.connect`** to an address given as numbers (`127.0.0.1:8080`): outside Windows it connects without blocking, and the readiness queue says when it is made (`runtime/net/src/net/connect.rs`). A name to look up, TLS and QUIC still connect on a helper thread.
- **No read that finds nothing** after one that found less than it could take: with edge-triggered readiness the socket is empty until its next event, so the read waits at once, as Tokio's does (`read_plain` in `runtime/net/src/net.rs`). The race that made the model call's token servers time out before: a server that writes its reply and closes at once gives one event for both, and the short read takes the reply but not the end. Now an event that says the other side closed is kept, and a read after it always asks the system (test `the_end_after_a_short_read_is_found`).
- **Worker threads start with their first task** (`runtime/native/src/rt_workers.rs`), not all at once: each costs about 0.1 ms.

`kavach run` grows the table of open files too, as the CLI starts. Same method as above: best of 9 runs in ms, as a range over 5 rounds, the programs in turns; *one core* is `taskset -c 5`, Kavach with `KAVACH_CORES=1`, against C++ on the same core; *all cores* nothing pinned, Kavach with 64 workers, C++ with 200 threads; load 22–29 on 64 threads. `start` is a program that spawns one `spawn cores` task, against an empty C program.

| Program | One core: before | One core: now | One core: C++ | All cores: before | All cores: now | All cores: C++ |
|---|---|---|---|---|---|---|
| `pingpong` | 193–199 | 177–185 | 197–201 | | | |
| `clients_cores` (100 × 100 trips) | 216–226 | 193–203 | 237–250 | 41–61 | 37–51 | 25–32 |
| start | | | | 7–8 | 2 | 1 |

`clients_cores` on all cores made 4 `recv` a round trip, now 2 (counted with `strace -f -c`): the reads that find nothing are gone, and with them a quarter of its system calls. It is still about 1.5× behind C++ on 64 cores: each read that waits costs an `epoll_wait` and a switch of coroutines, where C++'s blocking read does both in one call.

### Windows: completion-based reads and writes, against Go (2026-12-02)

Kavach on Windows now reads and writes sockets through completions, as Go does ([decision 0159](../../docs/decisions/0159-iocp-reads-and-writes-on-windows.md)). *Before* is Kavach at 67d6ddd, *now* at 3d4427ec3 (both `kavach build`, LLVM backend, release runtime); Go 1.22.6. Each figure is the best of 9 runs, in ms, and each cell gives the range over 3 rounds run one after another; the programs ran in turns. Times are whole processes started through `cmd /c start`, which alone takes 50–60 ms (the *start* row). The machine was quiet: 5.7–5.8 GB free and 7–20% CPU load before each run.

- *One core each:* pinned to CPU 2 from the start (`start /affinity 0x4`), `KAVACH_CORES=1`, `GOMAXPROCS=1`.
- *All cores each:* nothing pinned or set: Kavach has 24 workers and Go's `GOMAXPROCS` is 24. `clients.kav` spawns its tasks with a plain `spawn`, so they share one worker, while Go's goroutines use every core.

| Program | One core: Kavach before | One core: Kavach now | One core: Go | All cores: Kavach before | All cores: Kavach now | All cores: Go |
|---|---|---|---|---|---|---|
| start (`cmd /c exit`) | 50–58 | | | 55–60 | | |
| `pingpong` | 288–299 | 258–277 | 249–254 | 273–286 | 244–253 | 231–240 |
| `clients` (100 × 100 trips) | 342–343 | 308–317 | 281–289 | 309–319 | 285–293 | 121–130 |

**What the numbers say:** with completions, Kavach is 7–11% faster than before on both programs and both core counts. Without the 50–60 ms the start takes, `pingpong` on one core went from about 240 ms to 210, against Go's 195: about 21 µs a round trip against 20. `clients` on one core is now 10% behind Go. On all cores, Go spreads the 200 goroutines of `clients` over every core, while `clients.kav`'s plain `spawn` keeps them on one: a `spawn cores` version would compare like for like.

### Windows: `spawn cores` against Go, and no look (2026-12-02)

`clients_cores.kav` spawns its client and echo tasks with `spawn cores`, so on all cores they spread over a worker per core, as Go's goroutines do: the like-for-like twin of `go/clients`. *Before* is Kavach at 554bf7dd; *now* adds the three changes of [benchmarks/http](../http/README.md#cpu-per-request-profiled-2026-12-02), of which only one touches these programs: a worker no longer looks at its completion port before it sleeps. Same method as above (best of 9, 3 rounds in turns, ranges over the rounds, in ms, whole processes); each run now starts through `Start-Process`, with a 10-second limit. The machine was quiet: 0–33% CPU load before each run.

| Program | One core: Kavach before | One core: Kavach now | One core: Go | All cores: Kavach before | All cores: Kavach now | All cores: Go |
|---|---|---|---|---|---|---|
| start (`cmd /c exit`) | 54–64 | | | 56–60 | | |
| `pingpong` | 248–258 | 254–258 | 246–251 | 246–256 | 248–249 | 235–238 |
| `clients` (100 × 100 trips) | 311–317 | 298–307 | 274–293 | 287–301 | 283–310 | 119–130 |
| `clients_cores` (100 × 100 trips) | 300–309 | 297–315 | | 130–147 | 122–143 | |

**What the numbers say:** like for like on all cores, `clients_cores` takes 122–143 ms against Go's 119–130: without the 55–60 ms start, about 75 against 65. On one core, plain `spawn` and `spawn cores` are the same program, 10% behind Go. Dropping the look changed none of these beyond the spread of the rounds.

**A hang, found here and fixed.** `clients` and `clients_cores` sometimes never ended: every task waited and the worker slept on its completion port. Pinned to one core with one worker, `clients` hung in 8 of 150 runs at 554bf7dd and in 21 of 400 with the changes above; `clients_cores` on all cores in 4 of 150; `pingpong` in none of 150. The runs the 10-second limit stopped (1–2 of each 27 above) are left out of the table.

The cause was not the network's waiting. Each run leaves its 100 connections' ports in `TIME_WAIT` for two minutes, so hundreds of runs in a row fill the system's 16,384 ports, and a client's `net.connect` then fails with "Only one usage of each socket address" (os error 10048). `main` passes that error on with `try`, and in native code a function that failed waited for its tasks without cancelling them, though [spec 9.2](../../docs/spec/09-concurrency/02-tasks-never-leak.md#92-structured-tasks-never-leak) says it cancels them. So `main` waited for `serve`, which waited in `accept` for the client that never came. Every hung run had that error, and every run with it hung. Now a failing function cancels its tasks (`compiler/kir/src/lower_tasks.rs`; test `tests/conformance/09-concurrency/a-failing-function-cancels-its-tasks.kav`): pinned, 400 runs each in a row, none hung; 123 of `clients` and 182 of `clients_cores` ended at once with that connect error instead, `pingpong` none. Waiting before a run while more than 6,000 ports were in `TIME_WAIT`, 400 runs of `clients` pinned, of `clients_cores` pinned and of `clients_cores` on all cores all ended, and all but one did their 10,000 trips (that one ran out of system buffers, os error 10055). So to measure many runs in a row on Windows, wait between them while `netstat -an` shows thousands of ports in `TIME_WAIT`.

### Many clients at once (`clients`)

Measured 2026-11-03, Linux (WSL), in ms:

| Way | 100 trips each | 1,000 trips each |
|---|---|---|
| Kavach, a thread per task | 920 | 5,500 |
| **Kavach, a coroutine per task** ([decision 0048](../../docs/decisions/0048-tasks-as-coroutines-per-core.md), step 1) | **121** | **1,040** |
| Kavach, `spawn cores` on 24 workers (2026-11-06; [measured here](../../docs/architecture/tasks-on-all-cores.md#measured-so-far)) | 90 | 257 |
| Kavach, `spawn cores`, each worker looking at its sockets before it sleeps (2026-11-07, a slower day: C++ took 267–298 ms then; [measured here](../../docs/architecture/tasks-on-all-cores.md#measured-so-far)) | | 386–435 |
| C++, all 24 cores | 20 | 93 |
| C++, one core (`taskset -c 0`) | | 345 |
| Python | 1,180 | |

**What the numbers say:** with a thread per task, Kavach was far behind C++. Its tasks take turns, one at a time ([decision 0020](../../docs/decisions/0020-tasks-take-turns.md), stage 1), while C++ runs 200 threads on 24 cores. And each turn passes between operating-system threads: with 200 tasks, a thread waits through many turns before its own, falls asleep, and the system takes tens of microseconds to wake it on another core. Even on one core, C++ is 16× faster, because its threads switch on the same core. Kept on one core with `taskset`, Kavach falls to 1,741 ms on Linux, but on Windows it gets slower (6.9 s → 15.8 s), so that is no general fix. Now each task is a coroutine on the main thread, and passing the turn switches stacks without the operating system: 5.3× faster. C++ is still ahead: it runs on 24 cores, and even on one core its blocking reads make fewer system calls per trip than Kavach's try-then-wait. Tasks on all cores are decision 0048's next steps.

**Profiled on one core** (2026-11-05, WSL, 100 clients × 1,000 trips, `samply`): Kavach 0.72 s (user 0.29 s, system 0.36 s), C++ on one core 0.48 s (user 0.03 s, system 0.38 s), C++ on all cores 0.19 s. The system time is the same; the difference is 0.25 s of user time, about 1.25 µs a round trip. In the profile, `send` and `recv` themselves take about 55% (the kernel's work, which C++ does too), and the rest is spread thin over the scheduler's wait (its turn, the poller's lock and `HashMap`, coroutine switches, thread-locals), no function above 2%. The tries that would block are not the cost: skipping a read when no event came since the socket was emptied (as Tokio's readiness flags do) took half the reads off and changed nothing measurable, so it was not kept. Closing the gap means a shorter wait path as a whole: the poller's registration without a lock and a SipHash map, and fewer layers between `conn.read()` and the coroutine switch.

