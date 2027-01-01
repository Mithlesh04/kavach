# The runtime under checkers (2026-12-01)

The [`unsafe` audit](unsafe-audit.md) read every `unsafe` block. This page is the other half of to-do item 2 (foundation 3): the native runtime **run** under memory, leak and thread checkers, and what they found.

## How to run it

```
sh scripts/memcheck.sh [check...]                 # Linux, macOS, Git Bash with Docker
powershell -File scripts/memcheck.ps1 [check...]  # Windows
```

The script builds the Docker image `kavach-memcheck` (the Linux gate's image, plus Valgrind and a nightly Rust with its source and Miri), and runs the checks in a container of at most 4 CPUs and 8 GB. The build stays in the volume `kavach-memcheck-target`; the log goes to `.kavach/memcheck/memcheck.log`. The checks, in order:

| Check | What runs |
|---|---|
| `asan-lib` | `runtime/native`'s own tests under AddressSanitizer (`-Zsanitizer=address`, the standard library rebuilt with it) |
| `asan` | Conformance programs built against a runtime library made with AddressSanitizer, and run; LeakSanitizer is on |
| `valgrind` | The same programs built against a plain runtime library, run under Valgrind's memcheck with `--leak-check=full`; a definite leak is an error |
| `tsan-lib` | `runtime/native`'s own tests under ThreadSanitizer |
| `tsan` | The `09-concurrency` programs against a runtime library made with ThreadSanitizer |
| `miri` | The test modules of `runtime/native` that are plain Rust, under Miri |

The programs come from `tools/cli/tests/memcheck.rs`, a test target ignored by default: chapters 6, 8 and 9 in full, the standard library's connections, servers and durable writes in full, `15-gpu/gpu-fn-uses-math.kav`, and one in 8 of the rest (`MEMCHECK_SAMPLE` changes it), chosen by a hash of the path. A program fails when the checker reports anything, when it ends on a signal or runs past 10 minutes, or when it prints or exits other than the interpreter does. GPU work runs on the CPU (`KAVACH_GPU=off`): the container has no GPU. Valgrind leaves out the programs its slowness or memory breaks, and ThreadSanitizer one (below).

### The `memcheck` feature

The runtime keeps memory to reuse it: small blocks in lists per size (`small_blocks.rs`), big blocks freed kept for the next of their size (`rt_memory.rs`), and small objects in a pool that generated code takes from directly (`pool.rs`). A checker sees those as a few big blocks that live for ever, so it can't see an object used after it was freed, or one never freed.

The cargo feature `memcheck` of `kavach-runtime-native` turns all three off: every object comes from the system allocator and goes back to it. The pool's lists and block then stay empty, so generated code calls the runtime for each object. The programs in `asan`, `valgrind` and `tsan` link a runtime library built with it. It is slower, and release builds and `kavach` itself never turn it on. The `-lib` checks run without it, as the runtime ships.

### Linking a checked runtime

`kavach build` links with `$CC` and takes the runtime library from `KAVACH_RUNTIME_LIB` ([`link.rs`](../../compiler/link/src/link.rs)). The script points both at its own: a linker that drops `-s`, so a report names functions, and adds the sanitizer's run-time library from the nightly Rust (`librustc-nightly_rt.asan.a`, `…tsan.a`). Only the runtime is instrumented; the program's own generated code is not.

## What the checkers found

### Fixed

| # | Found by | What | Fix | Test |
|---|---|---|---|---|
| 1 | LeakSanitizer, every program | Each thread leaked 40 bytes: the `Data::Slots` cell `heap::data` gives for an object with only slots was a box leaked per thread, lost when the thread ended. An `on threads` loop starts a thread a round, so a long loop lost 40 bytes a round. | The cell is a thread-local that is never dropped (`ManuallyDrop`), so it needs no memory of its own. | `heap::tests::the_data_of_slots_takes_no_memory` |
| 2 | LeakSanitizer on `09-concurrency/waiters-on-other-cores-each-get-the-value.kav`, then measuring | With tasks on all cores, memory grew without end: a million rounds of 8 short `spawn cores` tasks went from 12 MB to 360 MB in two minutes, and stayed at 8 MB with the system allocator. The spawning thread makes the copies a task on another core frees, and each core's object pool (`pool.rs`) kept every object freed on it, with no limit. | As `small_blocks.rs` already did: a thread's own pool counts its free objects per size, and passes half a list on to the shared lists once it holds 1 MB of one size; a thread whose block runs out takes them from there. The same loop now stays at 30 MB. | `pool::tests::a_thread_that_frees_much_passes_objects_on` |
| 3 | Valgrind on `03-functions/function-values-are-passed-returned-and-stored.kav` and `08-capabilities/function-values-carry-their-makers-rights.kav` | A use after free in generated code, in both backends. A call borrows the function it calls when that is a place (a local, a list's item), and an argument that was the local's last read moved it (`moves.rs`): when `steps[1]` was called on what `steps[0]` gave, the list was freed, with the function from `steps[1]`, before the call; in `f(f(n))` the inner call let go of `f`. Natively the freed object was usually still intact, so the output was right; when the arguments made new functions, the call ran one of them: 1020 instead of 21. | `kavach_kir::borrows::callee_kept`, which both backends ask: the call takes its own reference when an argument moves the local, or gives it a new value. | `tests/conformance/06-memory/a-function-read-from-a-list-outlives-the-lists-last-use.kav` (1020 natively before), `borrows::tests::a_callee_is_not_borrowed_from_a_local_an_argument_moves` |
| 4 | Miri (Stacked Borrows), the test harness itself | Blocks handed out again kept their last owner's pointer, which reaches only what that owner used: a 56-byte buffer's block reused for 64 bytes, or grown in place from 56 to 59, couldn't write its end; freeing a 2-byte text wrote the free list's 8-byte address through a 2-byte pointer. The machine code did nothing wrong, but under Rust's rules it is undefined behaviour, which the optimizer may exploit. | Every block is given out, grown and freed through a pointer that reaches all of it (`rt_memory.rs`, `whole`: the block's address is exposed when first given out). | `rt_memory::tests` (three, under Miri) |
| 5 | Miri, `lists::tests::packed_lists_with_a_limit_free_what_they_took` | `rc::free` read the object's header after taking the object apart as a `Box`, which ends the header's borrow. | The header's kind, type and size are read first. | That test, under Miri |
| 6 | LeakSanitizer on `06-memory/crossed-updates-never-wait-for-ever.kav` and `a-shared-shown-inside-a-crossed-update-never-waits-for-ever.kav` (the server's daily run, 2026-12-09) | A task that panicked while taking a `Shared` value's lock (an `update` inside its own, or a wait that would close a circle of `update`s) kept one reference to the `Shared`: the runtime operation owned its operand and let go of it only after the lock was taken. The same for a text or JSON showing a `Shared`. Natively built programs printed `leak: a Shared value … a cycle keeps it` with `KAVACH_CHECK_LEAKS`, which the native suite didn't look for. | `rc::Owned`: the operand of `Shared`'s lock, get and set, of `print`, of a text's `{…}` and of `json.of` and `json.stringify` is let go of as a panic unwinds out of the operation. The native suite fails on a `leak:` line the interpreter doesn't print. | `06-memory/a-task-whose-update-panics-lets-go-of-its-shared.kav` and the two programs above, through `tools/cli/tests/native.rs`; `send::lock_tests::a_crossed_wait_in_json_of_panics_at_its_line` |

### Noise, and why

| What the checker said | Why it is not a bug | Handled by |
|---|---|---|
| ODR violation in SDL3's `miniz.h` and `stb_image.h` (AddressSanitizer, `asan-lib`) | SDL3's C constant arrays, which the linker merged into one. Rust has no one-definition rule to break. | `detect_odr_violation=0` |
| `stack-use-after-scope`, then `stack-buffer-overflow`, after a task panics (`06-memory/crossed-updates-never-wait-for-ever.kav` and the programs whose tasks panic) | A panic unwinds a task's coroutine stack, and ASan can't clean the unwound frames' marks on a stack it doesn't know (it says so: "ignoring requested `__asan_handle_no_return`", google/sanitizers#189). Later frames there that ASan doesn't instrument looked like they wrote into dead variables and red zones. | The runtime is built with `-Cllvm-args=-asan-stack=0`: ASan checks the heap, not the stack |
| Leaks in programs where `main` panicked (Valgrind sees what `main` held when the panic ended the program) | By design: the program ends at once (spec 5.8). A spawned task's panic frees what it held since [decision 0160](../decisions/0160-a-panic-frees-what-its-task-held.md) (in LLVM builds), so a leak after one is found. | `memcheck.rs` lists them as "leak after a panic" when the program's exit code is 101, and doesn't fail them |
| A task body's 88-byte box leaked, now and then, with `spawn cores` | A task sent to another core keeps its body's box on its coroutine's stack until it returns, and a worker with nothing left to do sleeps inside the last task's `end`. The box lives until the worker's next task. LeakSanitizer doesn't scan coroutine stacks. Item 2's loop shows nothing is lost. | `leak:runtime/native/src/rt_workers.rs` in the LeakSanitizer suppressions |
| A task's or `main`'s panic ends the program with the checker's exit code (99 or 86) in place of 101 | The checker reports the leak a panic leaves (above) through the exit code. | `memcheck.rs` takes a checker's exit code after a panic as the panic's |
| Programs whose output depends on timing printed otherwise under Valgrind: which call a `limit` refuses, which task ends first, an idle connection's timeout, a sleep over before its task's first turn, a receiver gone before a `put`, a `select` with `after 50.ms`, a task's ticks beside another's answer, a `within 1.seconds` (12 programs) | Valgrind runs a program 20 to 50 times slower, one thread at a time. | Not run under Valgrind (`KAVACH_MEMCHECK_SKIP` in the script); they run under ASan |
| Miri: "memory leaked", for the object pool's 4 MB blocks and the table of types | They live as long as the program, by design (`pool.rs`: blocks are never freed, their objects are reused), and the pool keeps their addresses as numbers, which Miri can't follow. | `-Zmiri-ignore-leaks` |
| ThreadSanitizer: "encountered an incompatible memory layout but was unable to disable ASLR" (the build server, 2026-12-09) | It turns address randomization off with a `personality` call, which Docker's default seccomp profile refuses; a kernel with many random address bits leaves it no layout otherwise. | The container runs with `--security-opt seccomp=unconfined` when the checks include `tsan` or `tsan-lib` |
| Valgrind: an 8-byte read past a block in glibc's `strncmp`, from `is_dst` as the loader opens a library (`15-gpu`, loading Vulkan) | glibc reads a word at a time, never past the page; a known false report. | `glibc-loader-run-path-strncmp` in the Valgrind suppressions |
| AddressSanitizer and ThreadSanitizer: "requested allocation size 0x4000000000000000 … exceeds maximum supported size" in `rt_memory::tests::a_refused_block_is_given_back_when_asked` (`asan-lib`, `tsan-lib`) | The test asks for 4 EB to see the system refuse it; by default a sanitizer's allocator stops the program at a size it can't give. | `allocator_may_return_null=1`: it gives a null pointer, as the system does |
| Miri: "resource exhaustion" in `rt_memory::tests::a_refused_block_is_given_back_when_asked` | The test asks for 4 EB to see the system refuse it; Miri stops the program instead of refusing. | `#[cfg_attr(miri, ignore)]` on the test |
| Miri: "unsupported operation: Miri only supports calls to mmap which set the flags argument to MAP_PRIVATE\|MAP_ANONYMOUS", in `mapped_lists::tests` | Those tests map a file; the test filter `lists::` takes them in too. | `--skip mapped_lists::` in `MIRI_TESTS` |
| Miri: "Miri does not support calls to madvise with advice other than …", as the pool takes a 4 MB block (`pool::tests`) | A block of 2 MB or more asks for huge pages (`huge_pages.rs`), a hint Miri doesn't model. | `huge_pages::advise` asks nothing under Miri (`cfg!(miri)`) |
| Under ThreadSanitizer, `09-concurrency/a-panicking-task-frees-what-it-held.kav` printed `memory stayed flat: false` | ThreadSanitizer keeps about 50 KB for each task that panicked: 464 MB after 9,000, 1.85 GB after 36,000. With the same runtime built without it, the program's memory grew by 0 (2026-12-15). | Not run under ThreadSanitizer; it runs under ASan and Valgrind |
| Under Valgrind, `09-concurrency/a-waiting-cores-task-gives-its-worker-to-others.kav` and `many-file-reads-at-once-each-get-their-own-file.kav` were killed | 200 and 300 tasks at once, with 512 MB stacks each, take Valgrind past 12 GB, and the system ends it. | Not run under Valgrind; they run under ASan |
| Under Valgrind on a busy machine, `14-standard-library/http2-clients-past-the-streams-allowed-are-cut-off.kav` printed `still served` for 101 streams | The client waits 500 ms for the server to close the connection, too short for Valgrind under load. Run alone, it was right both times, with no error. | Not run under Valgrind; it runs under ASan |
| Under Valgrind, `09-concurrency/a-stack-overflow-stops-only-its-task.kav` and `14-standard-library/http-serves-many-clients-on-every-core.kav` ran past 10 minutes, and `09-concurrency/ended-tasks-are-let-go.kav` was killed | Filling the stack, many clients on every core, and 300 tasks with 512 MB stacks each are more than Valgrind can run in time or map. | Not run under Valgrind; they run under ASan |

## What ran

The last full run, on 2026-12-01 (`scripts/memcheck.sh` with every check, nightly Rust 1.102.0 of 2026-11-29, Valgrind 3.18.1, 4 CPUs):

| Check | What | Result | Time |
|---|---|---|---|
| `asan-lib` | `runtime/native`'s 53 tests | all pass, no report | 4 min (1 s to run) |
| `asan` | 386 programs: chapters 6, 8 and 9 in full (75, 39 and 67), 123 of the standard library's (67 of them connections, servers and durable writes), and a sample of the rest | no report; 10 leaks after a panic | 6 min to build the runtime, 21 min to run |
| `asan` (GPU search on) | the 36 `15-gpu` programs that run natively | no report | 2 min |
| `valgrind` | 376 programs: the same, but the 10 that are skipped under it | no error; 16 leaks after a panic | 4 min to build the runtime, 24 min to run |
| `tsan-lib` | `runtime/native`'s 53 tests | no race | 3 min (5 s to run) |
| `tsan` | the 67 `09-concurrency` programs that run natively | no race | 3 min to build the runtime, 3 min to run |
| `miri` | 37 of `runtime/native`'s tests (the plain-Rust modules) | no undefined behaviour | 17 min |

All of it took about 90 minutes with the builds already in the volume (cargo's own caches); from an empty volume, the builds add about an hour: `kavach` 9 minutes, and each checked runtime and standard library 5 to 10.

Before the fixes, the first ASan run reported a leak in every program (item 1); after that fix, 11 of 385 (10 leaks after a panic, and the task body's box). The first Valgrind run reported 28 of 385: the use after free in 2 (item 3), 16 leaks after a panic whose exit code was counted as a difference, 7 differences of timing and 3 programs too big for Valgrind.

## Not checked, and what is left

- **The program's own code** is not instrumented, only the runtime: a use after free in generated code shows only when the runtime frees the object (fixed item 3 was found that way, by Valgrind, which watches all code).
- **No stack checks under ASan** (`-asan-stack=0`, above). They would need the coroutine switches told to ASan (`__sanitizer_start_switch_fiber`), which `corosensei` doesn't do.
- **ThreadSanitizer isn't told of coroutine switches** either (`__tsan_switch_to_fiber`). Tasks that take turns on one thread are one stream to it, which hides nothing, as they never run at once; what it checks is the runtime's threads: `spawn cores` workers, `spawn thread`, I/O and timers. Only `09-concurrency` runs under it.
- **Miri runs only the plain-Rust test modules** (`MIRI_TESTS` in the script). The others (`rt_par`, `rt_end`, `rt_files`, `rt_cli`, `crash_stack`, `lib_calls`, `rt_std`, `rt_gpu`, `rt_math`) were not tried: they reach files, signals, threads of the scheduler or C. Nor the two tests that loop 200,000 times.
- **The GPU** is never a real one: the container has none, so `15-gpu` runs on the CPU, and once more with the usual search for a GPU, which finds none.
- **`15-gpu/gpu-fn-uses-math.kav`'s crash at exit** (`malloc_consolidate(): unaligned fastbin chunk detected`, under load, 2026-11-19) did not show: the program is clean under ASan and Valgrind, with the GPU off and with the search. Still open.
- **`kavach run --native` and the interpreter** run inside `kavach`, which is not built with a checker.
- **Windows and macOS**: the checkers run on Linux only.
- **Memory held by a panicking task** is freed as the panic unwinds ([decision 0160](../decisions/0160-a-panic-frees-what-its-task-held.md)), in both backends' code. Values on their way that decision 0160 leaves out (the parts of a value being built when a later part panics, a collection a panic stops in the middle of changing) still leak.
- **An idle core keeps its last task's coroutine** (its stack and body) until its next task, inside the scheduler's `end` (the LeakSanitizer noise above). It is one per core, so bounded.
