# Audit of `unsafe` Rust (2026-11-26)

Every `unsafe` block, function, `impl` and `extern` in the Rust code, read and checked against its `SAFETY:` comment. This is part of step 1 of the [to-do](../vision/todo.md), "Foundations audit and reliability". Each finding is fixed with a test; this file says which are done.

- **How:** read-only. Nothing was built, run or tested. The runtime run under memory, leak and thread checkers is in [memcheck.md](memcheck.md).
- **What was searched:** ripgrep over `compiler/`, `runtime/`, `tools/`, `interop/`, `stdlib/` and `editors/`, for `unsafe {`, `unsafe fn`, `unsafe impl`, `unsafe extern`, `#[unsafe(...)]` and `allow(unsafe_code)`.
- **Who reviewed what:** an AI agent read the code, runtime/process and runtime/native in parts. Every (a) finding was re-read against the code; (a) 1 was confirmed again by a maintainer's session. The (b) items are as found, each to be confirmed when fixed.

## Lint configuration

- `Cargo.toml` has `[workspace.lints.rust] unsafe_code = "deny"`. Every crate under compiler/, runtime/ and tools/ has `[lints] workspace = true`. No crate lacks it, and none overrides it.
- **runtime/native turns the lint off for the whole crate:** `#![allow(unsafe_code)]` at lib.rs:17. Every per-item `#[allow(unsafe_code)]` in the crate is therefore decorative, and new unsafe anywhere in the crate is never flagged. rt_map.rs:9 adds a redundant `#![allow]` of its own.
- **runtime/process allows it per file.** Every system-call file has its own `#![allow(unsafe_code)]`. That is fine.
- **runtime/gpu and runtime/matrix allow it per item**, on one item each. That is fine.
- **Hits in tools/cli/tests, tools/svd, compiler/checker, compiler/parser tests and compiler/backend/llvm/src/pointers.rs** are Kavach source text inside Rust strings: Kavach's own `unsafe { }` (spec 6.4). They are not Rust unsafe.

## Summary table

"Unsafe items" counts `unsafe {`, `unsafe fn`, `unsafe impl` and `unsafe extern`, including fn-pointer types and tests. The `#[unsafe(no_mangle)]` exports are counted separately.

| crate | unsafe items | `no_mangle` exports | allowed by AGENTS.md section 8? | blocks without `SAFETY:` | (a) | (b) |
|---|---|---|---|---|---|---|
| runtime/native | 189 | 96 | yes (decision 0016) | 0 blocks; 4 `extern` declaration blocks have no comment (unwind_tables.rs:22 and :29, rt_ptr.rs:16, crash_stack.rs:186); send.rs:94-105 has one comment for six impls | 4 | 22 |
| runtime/process | 104 | 0 | yes (decisions 0105 and 0110) | 1 (parts_windows_net.rs:97) | 2 | 7 |
| runtime/gpu | 1 | 0 | yes (decision 0077) | 0 | 0 | 0 |
| runtime/matrix | 1 | 0 | yes (decision 0111) | 0 | 0 | 1 |
| **compiler/interp** | **1** (`unsafe impl<T> Send for Baton<T>`, tasks.rs:83) | 0 | **no: a policy violation** | 0 | 1 | 1 |
| everything else | 0 | 0 | | | | |

**Policy issues:**

1. **compiler/interp/src/tasks.rs:82-83** has Rust `unsafe` outside the four allowed places, with no decision record. Either:
   - add a decision record and an exception in AGENTS.md section 8; or
   - remove it. This is preferred: wrapping in a struct whose Send comes from `Mutex` doesn't work for `Rc`, so the real fix is to make the cross-thread hand-off explicit. See (a) 5.
   - **2026-11-26:** kept, as removing it needs a large redesign: a task's thread starts with a copy of the spawner's frame and the program's tables, all holding `Rc`s, and gives back a result holding them too. Safe Rust would need values with atomic counts, or a copy into a form that is `Send`, at every spawn and wait. It is now `unsafe impl<T: Crosses> Send for Baton<T>` in `compiler/interp/src/baton.rs`, for four kinds only. The decision record is [decision 0146](../decisions/0146-interpreter-task-hand-off.md), and AGENTS.md section 8 names it.
2. **runtime/native's crate-wide allow** means the lint enforces nothing there. See the closing note.
3. Decision 0077 says `unsafe` is allowed only in `runtime/native`, then makes the gpu exception; that is consistent with AGENTS.md. Decision 0111 says matrix has "one `unsafe` call", and that is true.

## (a) Likely bugs

Each is fixed with a test that fails before the fix. Each finding says when it was fixed; the others are open.

### 1. Packed lists with a limit: `Vec::from_raw_parts` and dealloc get the wrong capacity

- **Status:** Fixed 2026-11-26, "Keep packed list buffers at their real capacity", test `runtime/native/src/lists.rs` (`packed_lists_with_a_limit_free_what_they_took`, which watches the allocator through `rt_memory::watch`). No conformance test: a program can't see the wrong size, as `KAVACH_CHECK_LEAKS` counts objects, not bytes.
- **Where:** runtime/native/src/lists.rs:48-65 (`with_packed`) and rc.rs:23-27 (`free`).
- **Two formulas disagree:**
  - `free` rebuilds the buffer with `cap = l.cap * size / 8`, which rounds down.
  - `with_packed` uses `words_for(l.cap, size)`, which rounds up.
  - `with_packed` also cuts `l.cap` to the limit after `f` may have grown the Vec, so the next rebuild states a smaller capacity than the real allocation.
- **Scenario A:** `List<UInt8>` with `capacity(5)`. `room_for_limit` gives a 1-word buffer, `with_packed` sets `l.cap = min(8, 5) = 5`. `free` then computes 5 × 1 / 8 = 0, so `Vec::from_raw_parts(ptr, 0, 0)` is UB by the API contract, and the buffer leaks. Every such list leaks one allocation, and `KAVACH_CHECK_LEAKS` counts objects only, so it never shows. With `List<UInt8>.capacity(100)`, the 13-word (104-byte) buffer is freed as 100 / 8 = 12 words (96 bytes).
- **Scenario B:** `Ring<UInt8>` with `capacity(9)` and 11 pushes.
  1. `drop_first` → `with_slots` repacks the buffer to exactly 1 word, so `l.cap` = 8.
  2. The next push needs 2 words. `w.push(0)` grows the Vec to 4 words (RawVec's minimum), and `l.cap = min(32, 9) = 9`.
  3. The next `with_packed` rebuilds the Vec with capacity `words_for(9, 1)` = 2 although 4 were allocated. A later realloc or drop hands the global allocator a 16-byte layout for a 32-byte block.
- **Impact:** UB under the `GlobalAlloc` contract. With today's allocator (rt_memory.rs and small_blocks.rs), it files the block in a smaller class or leaks it. That is no corruption yet, but any allocator change makes it heap corruption.
- **Fix:**
  - Use one formula everywhere: `words_for(l.cap, size)` in `free` too.
  - In `with_packed`, when the limit cuts `l.cap`, rebuild the buffer at exactly `words_for(l.cap)` words.
  - Add `debug_assert_eq!(v.capacity(), words_for(l.cap, size))`.
  - Test a `Ring<UInt8>.capacity(9)` with 20 pushes, and `List<UInt8>.capacity(5)` made and dropped in a loop, checking the allocator's byte count.

### 2. `Shared`'s lock depth is read after the lock is released, so `update`'s panic list keeps stale cells

- **Status:** Fixed 2026-11-26, "Read a Shared lock's depth before letting it go", tests `runtime/native/src/send/lock_tests.rs` and `tests/conformance/09-concurrency/a-panic-in-one-update-loses-no-other-tasks-update.kav`. `unlock` gives the depth it left, worked out before `owner` is stored; `let_go_after_panic` lets go only of cells this task still owns. A cell leaves the thread's list whenever its lock is free, so the list holds at most the `update`s running inside each other. `a_panic_lets_go_only_of_the_locks_its_task_holds` failed before (`theirs let go`, `left: 0 right: 10`). The race itself showed in no run before the fix: neither the unit test with 8 threads × 50,000 updates nor the conformance test, built with LLVM and run 5 times on all cores. The value can't be shown freed under `KAVACH_CHECK_LEAKS`: the panicking task's frames keep their copy of the `Shared` (decision 0065), and the leak check then says "a cycle keeps it", which is wrong (as for `a-panic-inside-update-lets-the-value-go.kav`); left for a maintainer's review.
- **Follow-up 2026-11-28, "Skip the cycle report after a task panicked":** the false report is gone. After any task panicked, a native program leaves out the `Shared` report as it already left out the count of objects not freed, and spec 6.2 says so. Test: none in a test file, as the conformance runner doesn't set `KAVACH_CHECK_LEAKS`; `a-panic-inside-update-lets-the-value-go.kav`, run with `kavach run --native` and built, with `KAVACH_CHECK_LEAKS=1`, printed the report before and doesn't now. A real cycle in a program where a task panicked is no longer reported.
- **Where:** runtime/native/src/send.rs:198-212 (`shared_lock`), :71-78 (`unlock`) and :216-221 (`let_go_after_panic`).
- **What happens:**
  1. `shared_lock(p, false)` calls `c.unlock()`, which stores `owner = 0` once the depth reaches 0. Then it reads `c.depth.get()` (a plain `Cell`).
  2. With tasks on all cores (decision 0052), another worker can take the lock between the two and `depth.set(1)`. That is a data race on a non-atomic `Cell`, so formally UB already.
  3. The first thread then reads 1 and never removes the cell from its `UPDATING` list.
- **Consequences:**
  1. **Unbounded growth.** `UPDATING` grows by one `Arc` per lost race. Each later `update` pushes again.
  2. **Leaks.** The extra `Arc` makes `free_cell`'s `Arc::strong_count(c) == 1` false (send.rs:292), so the value the `Shared` holds is never released. `KAVACH_CHECK_LEAKS` then wrongly reports a cycle.
  3. **Broken lock after a panic.** If that task later panics (a task panic is caught, spec 9.1), `let_go_after_panic` sets `depth = 1` and `unlock()`s every stale cell, storing `owner = 0` while another worker holds it. Two workers are then inside the critical section, so `set_shared`'s `value.replace` and the release race, which can cause a double release and a use-after-free.
- **Scenario:** `spawn cores` tasks that all `counter.update(fn ...)` the same `Shared` in a loop, then any task panics.
- **Fix:**
  - Have `unlock()` return the new depth, computed before `owner` is stored. Use that value in `shared_lock` instead of reading `c.depth` again.
  - In `let_go_after_panic`, only unlock cells whose `owner == me + 1`.
  - Test: 8 core tasks doing 100k `update`s on one `Shared`, then a check that `UPDATING` is empty and the value is freed under `KAVACH_CHECK_LEAKS`.

### 3. Ctrl+C, SIGTERM or a panic runs end hooks that free heap objects while other threads still run

- **Status:** Fixed 2026-11-26, "Free kept objects only when main returns", test `runtime/native/src/rt_end.rs` (`a_stop_finishes_but_frees_nothing`). The split was taken: `rt_end.rs` keeps finishing hooks (`at_exit`: OTLP, the GPU's late errors, unread task errors, waiting coroutines), which run on every end, and freeing hooks (`free_at_end`: the `Drop`, `Display` and JSON-check closures, kept GPU lists, known keys), which only `run_entry` runs, after `main` waited for its tasks. A lock in `rt_stop.rs` keeps a stop's hooks and that freeing apart. `own_form` and `rt_drops::run` still don't retain the closure (that would race on its count); the split is their argument, in their SAFETY comments. The same check written against the old code failed (`left: None right: Some("shown")`: the stop's hooks had let go of the `Display` closure). The crash itself didn't show before the fix: a built program printing a `Display` value on 5 cores, stopped with Ctrl+Break 30 times on Windows, always ended with 130; after the fix, 40 of 40 too. No integration test was added: the stop tests live in `tools/cli/tests/stopping.rs`, outside this change, and run on Unix only.
- **Follow-up 2026-11-27, "End a panic or exit without running destructors":** the split made a panic skip `kept::forget_all`. `std::process::exit` then ran the thread's thread-local destructors, and the GPU's kept lists (`RESIDENT`) let go of objects after another thread-local was destroyed. A native panic while using the GPU printed its message, then `cannot access a Thread Local Storage value during or after destruction`. Now a panic, `cli.exit`, a stop and a `spawn process` child that gave nothing back end through `rt_end::end_now`. It flushes Rust's output and the C library's, then calls `_exit` (Unix) or `TerminateProcess` (Windows): no destructors and no exit handlers, so nothing is freed while other threads may run. A second stop signal and running out of memory call `rt_end::quit`, which flushes nothing. The normal end (`run_entry`) is unchanged. Tests: `rt_end.rs` (`a_panic_ends_without_running_thread_local_destructors`, in a child process). It failed with `std::process::exit` (`a thread-local was dropped`). Also `tools/cli/tests/gpu_streams.rs` (`a_panic_in_a_round_is_the_cpus`, `a_sum_that_overflows_panics_as_the_cpu_adds_it`, `the_statement_keeps_its_own_checks_in_order`), which failed before.
- **A hang found with it, not caused by it:** `tasks_keep_their_own_sums` sometimes hung after `main` returned, while the process ended. A second GPU being opened in the background (`open_later`) was cut off inside its driver. Now that thread, and the one compiling kernels ahead, run through `kavach_runtime_gpu::in_background`. A finishing hook waits for them (`settle`, at most 10 s). Test: `gpu_streams.rs` (`a_short_program_ends_while_a_gpu_opens`), and every run there now has a time limit.
- **Follow-up 2026-11-28, "Show unread task errors plainly on a stop":** `unread_at_exit`, a finishing hook, printed the errors no `.wait()` read through `display`, which runs a type's `Display` closure: on a stop that is the signal's thread, while other threads may still run the program. Now, unless `main` returned (`rt_end::after_main`), the errors are shown in their plain form, with no closure run (`rt_display::without_own_forms`, a per-thread switch). Test: `rt_end.rs` (`a_stop_finishes_but_frees_nothing` checks the switch and that the stop isn't taken for `main`'s return); the race itself has no test, and nothing failed before. Still open: the hook reads a failed task's `result` and `quiet`, plain `Cell`s, while in a narrow window that task's own thread may still replace them, when it is cancelled or panics after it failed and before it ends.
- **Follow-up 2026-12-03, "Show a task's unread error only once it ended":** the hook now shows a failed task's error only when the scheduler says the task has ended (`is_done`, under the lock its `end` takes), as the `TaskObj` argument in `send.rs` requires of every reader. A task still ending on a stop shows nothing. Test: `rt_task_errors.rs` (`an_unread_error_shows_only_once_its_task_ended`); the hook before it read the error of a task that hadn't ended. Still open: on a stop, another thread letting go of a failed task's last copy (`free_task`) frees the error while the hook shows it; reference counts aren't atomic, so the hook can't hold it. That needs a design (in the to-do).
- **Follow-up 2026-12-06, "Keep a failing task's error text for a stop":** a task keeps its error's text, in its plain form, when it fails (`rt_task_errors::keep_text`, a `OnceLock` in its cell). A stop's hooks show that text and never read the error, so another thread freeing it in `free_task` no longer races them. Test: `rt_task_errors.rs` (`a_stop_shows_the_text_kept_when_the_task_failed`); the race itself has no test.
- **Where:** runtime/native/src/rt_stop.rs:34-43, lib.rs:247-250, and rt.rs:251 (panic). The hooks are `rt_drops::forget_all` (rt_drops.rs:81), `rt_display::forget_all` (rt_display.rs:42) and `rt_json_checks::forget_all` (rt_json_checks.rs:53).
- **What happens:**
  - `stop()` runs on a thread the sigwait thread spawns (Unix) or on the console-control thread (Windows), and calls `rt::run_at_exit()` without taking the turn.
  - The three hooks `release` closures. That is a non-atomic rc, and at 0 `kv_free` → `pool::give` writes into the global `kv_pool`, which generated code pops from inline with no lock.
  - This breaks the invariant behind `unsafe impl Sync for Global` (pool.rs:54-56) and `obj_mut`.
  - `rt_display::own_form` (:55-63) and `rt_drops::run` (:135-148) copy a closure out of the table and call it without retaining it, so a concurrent `forget_all` frees it under them.
- **Scenario:** a program with a `Display` or `Drop` type prints or drops in a loop, and the user presses Ctrl+C. The main thread reads freed memory, or follows a corrupted pool free list, and crashes instead of exiting cleanly with 130.
  - `let_holders_finish` (the grace period of decision 0088) widens the window.
  - `panic_with` on one core while `spawn cores` tasks run on the others is the same race.
- **Fix:** these hooks exist only for the leak check. Either:
  - make them return at once unless `kv_free_at_exit` is set (only on the normal path in `run_entry`); or
  - split `at_exit` into finishing hooks (OTLP, flush), which run everywhere, and freeing hooks, which run only from `run_entry`.
  - Test: SIGINT to a built program spinning on a `Display` print.

### 4. `fs.map` bytes are checked as UTF-8, then read a second time to copy

- **Status:** Fixed 2026-11-26, "Copy mapped bytes before checking them as text", test `tests/conformance/14-standard-library/fs-map-text-is-checked-utf8.kav`. The race itself has no test; the test checks that mapped text is still checked. The other users of mapped slices were checked: the font, image, audio and texture decoders, `display`, equality, hashing, slicing, base64 and the copies (`to_vec`) are safe Rust that trusts no earlier check, and JSON never reads `Bytes` as text. A change in the middle can give them wrong data, not broken values.
- **Where:** runtime/native/src/rt_bytes.rs:91-106 (`BytesTextRange`, `BytesText`), with rt_map.rs:29-36.
- **What happens:** `std::str::from_utf8(d)` validates the mapped bytes, then `new_text(t)` reads them again to copy them. Spec 14.3 says another program's writes show through, so a write between the two reads puts invalid UTF-8 into a Kavach `String`.
- **Why it matters:** downstream code assumes valid UTF-8. text.rs:26 and text_items.rs:85 use `from_utf8_unchecked`, and std's `chars()` uses unchecked reads, so a lead byte at the end reads past the buffer.
- **Scenario:** `const b = try fs.map("app.log")` while a logger appends, then `b.text()`. Something outside the program triggers it, though the window is narrow.
- **Fix:**
  - For `Data::Mapped`, copy first, then validate the copy: `String::from_utf8(d.to_vec())`. That is still one copy.
  - Check the other users of mapped slices (JSON, font, image and audio decoders) for the same check-then-reuse pattern.

### 5. compiler/interp: a task's last `TaskHandle` can drop on the task's thread after it gave up the turn

- **Status:** Fixed 2026-11-26, "Let a task's values go before its turn passes", test `compiler/interp/src/tests.rs` (`tasks_let_their_values_go_before_the_turn_passes`). `run_task` takes the handle by value and lets it, the work and the interpreter go before `end_turn`; a task that never ran lets its work go too, and the main task lets its `Tasks` go before `end(0)`. A thread notes when it has given its turn up, and `Drop for TaskHandle` checks it in debug builds. Before the fix the test failed in its first run: 7 handles were let go of by task threads that had given the turn up. `Baton` stays (see the policy issue): it moved to `compiler/interp/src/baton.rs`, and carries only the four kinds that implement `Crosses`, each saying where it is made, read and let go of.
- **Where:** compiler/interp/src/tasks.rs:252-256 (the `Job` closure), :418-421, and task_errors.rs:38-61 (`Drop for TaskHandle`).
- **What happens:**
  1. `child.run_task(work, span, &handle)` ends with `sched.end(id)`, which passes the turn on.
  2. The closure's own `handle: Arc<TaskHandle>` drops only after that.
  3. If it is the last `Arc`, `Drop for TaskHandle` runs on a thread without the turn. It calls `e.display()` on a `Value`, and dropping `result` drops `Value`s that hold `Rc`s, whose non-atomic counts the turn holder may be changing at the same moment.
- **How the last `Arc` ends up there:** after `sched.end` marks the task done, the parent can prune `frame.spawned` (tasks.rs:265-267) and drop the program's task value.
- **Scenario:** a server loop of `spawn handle(x)` whose result shares an `Rc` (a `String` or list) with the parent's variables. Rc counts are corrupted, which leads to a leak or a use-after-free. The window is small but real.
- **Fix:**
  - Pass `handle` by value into `run_task` and drop it (and anything else holding `Value`s) before `sched.end(id)`.
  - Give `Baton` a bound or a comment that names every place a `Baton` may be dropped.
  - Resolve the policy issue above.

### 6. runtime/process (Unix): `killpg` after the group may be gone kills a stranger's group

- **Status:** Fixed 2026-11-26, "Never signal a program's group after its reap", tests `runtime/process/src/reaped.rs` (the lock's logic: no signal after the reap, and a signal waits for a reap under way; these run on every system) and `runtime/process/src/unix.rs` (`a_group_is_ended_while_it_runs_and_signalled_only_while_held`, Linux and macOS only). The second fix was taken: `wait` first waits with `waitid(WEXITED | WNOWAIT)`, which leaves the program unreaped, then reaps it with `wait4` under a lock that `kill` and `close` take too; `kill` sends nothing once the reap is done. No test failed before: the old code had no state to test, and pid reuse can't be forced in a test. **Linux, 2026-12-05:** the first fix is taken there too: `wait` only looks with `waitid(WEXITED | WNOWAIT)` and the leader is reaped in `close` or when the tree is dropped, so `close` again ends programs that outlive the first one (`unix::tests::held`). macOS keeps the reap in `wait`, so there a program that outlives the first one and has closed its output is still not ended by `close`.
- **Where:** runtime/process/src/unix.rs:22-27 (`Tree::kill`), with lib.rs:181-194 (`kill`, `close`) and unix.rs:58-73 (`wait`).
- **What happens:**
  - `wait` reaps the leader with `wait4`, but `close(id)` still runs `killpg(group, SIGKILL)` when the Kavach `Child` is let go. A late `kill(id)` does the same.
  - The SAFETY comment's claim ("a group id isn't given to another group while any program is still in it") is true, but once every member has exited, the pgid is free.
  - Kavach starts each child with `process_group(0)`, so the next child to reuse that pid is a group leader by construction.
- **Scenario:** Sakshi-style tool driving. Child A (pid 1234) ends and is reaped, but its holder lives on. Thousands of spawns later, with pid_max 32768 in containers, child B gets 1234. Letting A go SIGKILLs B's whole tree, or any same-user group with that id.
- **Fix:**
  - Either keep the leader unreaped until `close`: wait with `waitid(P_PID, pid, WEXITED | WNOWAIT)`, `killpg` before the real reap, and take the rusage then;
  - or set a `reaped` flag, under a lock that `kill` also takes, and stop signalling once the group is empty.

### 7. runtime/process (Windows): the IP-helper table has no retry, so `free_port` falsely succeeds

- **Status:** Fixed 2026-11-26, "Ask again for IP helper tables that grew", test `runtime/process/src/parts_windows_procs.rs` (`a_table_that_grows_between_the_calls_is_asked_for_again`, `a_table_that_never_fits_is_an_error_not_an_empty_table`, with a fake IP helper). Before the fix they failed with `left: Ok(None) right: Ok(Some(30))` and `left: Ok([]) right: Err(122)`. A table that can't be read now makes `free_port` fail with `Failed`; `system.ports()` still lists nothing then.
- **Where:** runtime/process/src/parts_windows_procs.rs:82-104 (`table`).
- **What happens:**
  - The size comes from the first call, with one spare word.
  - If a connection opens before the second call, the call returns ERROR_INSUFFICIENT_BUFFER, and `table` returns an empty Vec.
  - `acts::free_port` then sees no holders and returns `Ok("ended:")` while the port is still held.
- **Scenario:** `free_port(443)` on a busy server.
- **Fix:** loop while the status is 122, growing to the returned size plus some slack, a few times. If it still fails, return an error, not an empty table.

## (b) Unclear safety arguments: need a fix, a stronger comment or a test

### runtime/matrix

- **Fixed 2026-11-26, "Check list sizes before the fast matrix product", test `runtime/matrix/src/tests.rs` (`fast_checks_the_sizes_before_reading`).** The check comes after the empty case, which reads nothing.
- **product.rs:96-127 (`fast_band`), with product.rs:23:** `product` is a safe `pub fn`, but `b`'s length is never checked against `m * p` before `gemm` reads `m × p` items from `b.as_ptr()`.
  - `lhs` is slice-checked, and the exact path panics on bad sizes; only `fast: true` reads out of bounds.
  - Today the sizes come from std.tensor (stdlib/tensor/ops.kav:175-186), and `matrix.product_id` is "only for the standard library". So it is safe only while `shapes.spread` and the Kavach slices always give exactly `m*k` and `k*p` items, and nothing checks that.
  - Fix, O(1): at the top of `product`, `assert!(a.len() >= n.checked_mul(m)? && b.len() >= m.checked_mul(p)?)`, with checked multiplications. That makes the safe function sound for any input.

### compiler/interp

- **Bounded 2026-11-26 with (a) 5:** `Baton` carries only kinds that implement `Crosses`, and each names where it is let go of. The decision record is [decision 0146](../decisions/0146-interpreter-task-hand-off.md).
- **tasks.rs:83:** `unsafe impl<T> Send for Baton<T>` has no bound on `T`, so any type can cross threads through it. Its argument ("only made, moved and opened by the task holding the turn") is broken by (a) 5. It also needs a decision record (see the policy issues).

### runtime/native: threads

- **heap.rs:308-311 (`obj_mut`), :340-344, :397-401:** the SAFETY text says "native code runs on one thread". That has not been true since decision 0020 (`rt::parallel`, tasks on all cores).
  - The real argument is that no object is reachable from two threads (send.rs's copy-on-spawn).
  - Also, these functions return unbounded-lifetime `&mut` that callers overlap. For example `set_limit` holds `obj_mut` and then `list_mut`, two live `&mut` to one object. That is UB under Stacked Borrows, though harmless in practice. Prefer raw-pointer field writes in such helpers.
  - Fixed 2026-11-28, "State the unclear safety arguments of the audit", test none: comments, and reads through a shared reference. The SAFETY text now gives the real argument (one thread reaches an object) and the rule that an `obj_mut` or `list_mut` lives for one statement, next to no other reference to the object. `set_limit` keeps to it already. `slot_area`, `list_len_items` and `unique`, which read a list's header while `obj(p)` lived, now use a new shared `list_ref`. `rc::free` still reads `o.ty()` after `Box::from_raw`; left, as it frees.
  - Fixed 2026-12-01, "Give every block a pointer that reaches all of it", test: Miri, which found it. `rc::free` now reads the header's kind, type and length before it takes the object apart. It was not a use after free: the box owns the memory until the end of its arm. But the `Box` ended the borrow `obj(p)` had given, so reading through it after was undefined behaviour under Stacked Borrows.
- **send.rs:304-318 (`copy`):** the comment says two threads can copy one object at once ("seen under load"). That contradicts the module invariant at send.rs:5-8 that "two threads ... must never hold the same object".
  - If two threads really reach one object, its non-atomic `rc` races too. The unsafe read of the `RefCell` hides a symptom.
  - Find which path lets two threads hold one object. The test named in the comment is `06-memory/drop-runs-once-for-copies-on-other-cores.kav`, so a `Drop` value's copies and `rt_drops::copied` are the likely place. Then state the invariant precisely.
  - Fixed 2026-11-28, "Copy a value into a new Shared on several cores", test `runtime/native/src/send/tests.rs` (`a_shared_made_on_many_cores_holds_a_copy_of_its_value`, which failed before). Found: `Shared(v)` kept `v` as it was, while `set` and `get` copy. In the named test, `drops` sits both in the `Shared`'s `Noisy` and in `main`'s `h`: reader tasks copy it out of the cell under its lock while `main` copies `handler`, which holds `h`, for each `call` task, so two threads read one object, and a `set` there would change its count while `main` changes it too. `new_shared` now copies the value with tasks on several cores, `copy` reads with `borrow()` again (one `unsafe` less), and send.rs's top states the invariant: every object is reachable from one thread's values, or only from one cell's value under its lock.
- **send.rs:90-105:** (`SharedCell`'s part fixed 2026-11-26 with (a) 2: its own comment gives the lock's Acquire and Release; `TaskObj`'s and `ChanObj`'s are as before.) One SAFETY comment covers six impls (`SharedCell`, `TaskObj`, `ChanObj`) and argues "only the thread holding the turn".
  - With many workers there is no single turn: `SharedCell` is guarded by its own spin owner, and `TaskObj`'s `Cell`s are written by the task's worker and read by the waiter's.
  - Write the real happens-before argument per type: the scheduler mutex in `end` and `wake`, and the spin lock's Acquire/Release.
  - Fixed 2026-11-28, "Copy a task's result for waiters on other cores", test `tests/conformance/09-concurrency/waiters-on-other-cores-each-get-the-value.kav` (it didn't fail before: the race doesn't show in a run). Writing `TaskObj`'s argument found two holes: waiters on several cores set `read`, a plain `Cell`, at once (now atomic), and each `retain`ed the one result, so two threads changed its count and held it (now each takes a copy when the task has copies elsewhere; a task with one copy still gives its value without one). `ChanObj`'s `unsafe impl`s are gone: its state is behind a `Spin`, so it is `Send` and `Sync` as it is.
- **pool.rs:54-56 (`unsafe impl Sync for Global`):** (comment updated 2026-11-26 with (a) 3: the stop's thread frees no object.) Depends on "one thread at a time while not parallel". (a) 3 breaks it. The JIT (`kavach run --native`) is never parallel, but its signal thread still runs.
  - Fixed 2026-11-28, "State the unclear safety arguments of the audit", test none: a comment. It names when the global pool is used (tasks taking turns: `run --native` and Cranelift builds), the scheduler's mutex that orders one thread's use before the next's, and that LLVM builds, the only ones on several cores, never read `kv_pool`.
- **rt_par.rs:240-242, 279-281, 351-410:** the SAFETY comments cover the ABI (capture count, the transmute to the chunk signature).
  - They don't cover that the chunks run on several threads at once over the same capture objects. Soundness rests on a compiler guarantee: chunk bodies never change a capture's rc and write disjoint slots.
  - Name that guarantee, and the compiler check that enforces it, in the comment.
  - Fixed 2026-11-28, "State the unclear safety arguments of the audit", test none: a comment. The top of rt_par.rs names `eligible`, `reduction`, `value_ok`, `store_ok` and `unshare` in `compiler/kir/src/par/analyze.rs`, and `call` and `call_red` point to it.
- **rt_drops.rs:135-148:** (fixed 2026-11-26 with (a) 3: the SAFETY comment says why the closure lives without being retained.) The `drop` closure from the global `TABLE` is called from any thread without retaining it. It is sound only while `drop` closures capture nothing, and while nobody releases them concurrently (see (a) 3).
- **small_blocks.rs:166-179, and pool.rs `give`:** a thread that only frees, never cutting a span, never registers `LEAVING`. Its free lists are lost at thread exit. That is a leak, not UB. Fix: `LEAVING.try_with(|_| {})` on the first `give`.
  - Fixed 2026-11-28, "Leave a free-only thread's blocks at its exit", tests `runtime/native/src/small_blocks/tests.rs` (`a_thread_that_only_frees_leaves_its_blocks_too`) and `runtime/native/src/pool.rs` (`a_thread_that_only_frees_leaves_its_objects`), which both failed before. `give` reaches `LEAVING` when it gives a block to an empty list, so the check costs one compare on a value already read.
- **rt_memory.rs:141-150 (`GlobalAlloc`):** the comment doesn't cover re-entry.
  - `refill` registers a thread-local destructor from inside `alloc`. That is sound only because std registers TLS destructors without the global allocator.
  - State that, and the thread-safety argument (a per-thread `Local`, and `SHARED` behind a mutex that never allocates). Name the existing test.
  - Fixed 2026-11-28, "State the unclear safety arguments of the audit", test none: a comment, which names the tests in `small_blocks/tests.rs`.

### runtime/native: FFI, platform and crash path

- **crash_stack.rs:121-148 (Windows stack walk):** every frame with no function entry is treated as a leaf, with `[Rsp]` as its return address. JIT frames whose table wasn't registered (jit_unwind.rs:117 skips code over 4 GB) make it walk wild memory inside the crash path.
  - Fix: allow a leaf only for the first frame, stop when Rsp doesn't grow, and bound Rsp with `GetCurrentThreadStackLimits`.
  - Fixed 2026-11-28, "Keep the Windows crash stack walk on its stack", tests `runtime/native/src/crash_stack.rs` (`the_walk_stays_on_the_stack_and_moves_up`, table-driven over the bounds check; `the_walk_ends_on_this_threads_stack`). All three were done. Neither test failed before: no test can put an unregistered JIT frame under the walk.
- **crash_stack.rs:96-105 (`prefix_number`):** reads 8 bytes before each function start. That is safe on PE. On ELF it assumes adjacent PT_LOAD segments; `-z separate-code` breaks that. Add a comment or a bound.
  - Fixed 2026-11-28, "State the unclear safety arguments of the audit", test none: a page can't be unmapped in a test. Both: off Windows the bytes are read only when they are on the function's own page, so a Kavach function that starts exactly on a page is left out of a crash report.
- **rt_ptr.rs:6-7, 185-193:** "C may free what Kavach allocated" holds on Windows only if the C library uses the same dynamic UCRT. A `/MT` library corrupts the heap.
  - Document the limit in spec 6.4 and 10.10, or export an allocator pair for C.
  - Fixed 2026-11-28, "Say freeing across C needs one C library", test none: documentation. Spec 10.7 ends its C section with the limit, and 6.4's `free` row points to it; 10.10 already has `<package>_free` for what a library gives. rt_ptr.rs says it too.
- **lib_calls.rs:64-74, 111-121:** a re-entrant library call (C callback → library) sets the stack limit again in `begin`, and `kv_lib_leave` never puts the outer one back. Deep recursion then hits the guard page instead of giving the overflow panic.
  - Fix: save the limit in `begin` and restore it on leave.
  - Fixed 2026-11-28, "Put a library call's outer stack limit back", test `runtime/native/src/lib_calls.rs` (`a_call_from_a_callback_puts_the_outer_limit_back`, which failed before: the inner call's limit stayed). Each call keeps the limit it found on a per-thread list, and `kv_lib_leave` puts it back. No C test: a C callback into a library function needs a test in `tools/cli/tests/`, outside this change.
- **Safe `pub extern "C-unwind" fn`s that dereference raw pointers:** `kv_set_functions` (crash_stack.rs:47, which carries `#[expect(clippy::not_unsafe_ptr_arg_deref)]`), `kv_print_str` and `kv_panic` via `rt::text` (rt.rs:285, `from_utf8_unchecked`), `kv_lib_text_in` (rt_ptr.rs:118), `kv_main`, `kv_lib_enter*`, `kv_par_for_red` (rt_par.rs:227).
  - Safe Rust in the workspace (the compiler crates link this library) can cause UB through them.
  - Make them `pub unsafe extern "C-unwind" fn` with `# Safety` docs. The ABI doesn't change.
  - Fixed 2026-11-28, "Mark exports that read raw pointers unsafe", test none: the compiler now checks every Rust caller. All exports whose parameters are raw pointers were done, not only those listed: also `kv_str_new`, `kv_format_text`, `kv_dec_new`, `kv_item_text`, `kv_map_get_text`, `kv_json_get_text`, `kv_json_get_number_or`, `kv_par_for` and `kv_par_for_rows`; and `rt::text` and `fan_out`, which they call. The backends only take their addresses, so no call site outside runtime/native changed. Left: `run_entry` (lib.rs), a safe `pub fn` that calls the entry pointer it is given; its caller is in `compiler/backend/cranelift`. Exports that take objects as `i64` stay safe: that is the generated code's whole ABI.
  - Follow-up 2026-12-03, "Say what run_entry's entry pointer must be", test none: a doc comment. `run_entry` stays a safe `pub fn`: making it `unsafe` needs an `unsafe` block in its caller, `compiler/backend/cranelift`, which AGENTS.md section 8 doesn't allow without a decision record. Its doc now says what the pointer must be and that only the backends call it. The choice is in the to-do ("The runtime audit, left").
  - Fixed 2026-12-06, "Make run_entry an unsafe fn", test none: the compiler checks every caller. A maintainer chose it ([decision 0178](../decisions/0178-run-entry-unsafe.md)). `run_entry` has a `# Safety` section; `kv_main` and the Cranelift JIT (`compiler/backend/cranelift/src/lib.rs`, `run_here`) call it in one `unsafe` block each, with a `SAFETY:` comment. The JIT's block is that crate's only `unsafe`, allowed on that statement only.
- **Closure-pointer transmutes:** rt_tasks.rs:354, rt_drops.rs:147, rt_display.rs:62, rt_json_checks.rs:87, rt_ai.rs:60 and rt_events.rs:32. All are right today, but nothing checks the closure's type against the expected signature. Use one helper with one SAFETY argument, plus a debug assertion on the closure's shape.
  - Fixed 2026-11-28, "Call closures from the runtime through one helper", test none: the six callers' tests run through it. `shapes::closure_fn::<F>` is an `unsafe fn` whose caller names the signature; it checks at compile time that `F` is pointer-sized and, in debug builds, that slot 0 isn't null. The shape itself isn't asserted: a closure object doesn't record its signature, and tests make closures of other types.

### runtime/native: data and text

- **rt_files.rs:46-58 (`read_words`):** builds a `&mut [u8]` over uninitialised Vec capacity and hands it to `Read::read`. That breaks `from_raw_parts_mut`'s "initialized" rule.
  - `vec![0u64; room]` uses `alloc_zeroed`, which gives fresh zero pages for large sizes without touching them. That removes both unsafe blocks and keeps the speed the comment is after.
  - Fixed 2026-11-28, "Read file pieces through the system's own read", test `runtime/native/src/rt_files.rs` (`big_pieces_hold_the_files_bytes_and_zeros_after`; it passed before too, as the old code worked in practice). `vec![0u64; room]` was measured first and was slower: a 1 GB file in 64 MB pieces took 0.8 to 1.2 s against 0.4 s, as freed big blocks the allocator keeps can't be reused for zeroed ones, and zeroing with `memset` took 0.6 to 0.7 s. So the bytes now go in through the system's read (`read` on Unix, `ReadFile` on Windows) into the Vec's spare capacity, with no Rust slice over memory not yet written: 0.39 to 0.43 s, as before. Two unsafe blocks remain, each sound; windows-sys gained two features of the same version.
- **rt_map.rs:29-36 (`Mapping::bytes`):** hands out `&[u8]` over memory another process may change, which breaks the rule that a shared reference's memory does not change. (a) 4 is the concrete case. Say so in the comment, and list which users read twice.
  - Fixed 2026-11-28, "State the unclear safety arguments of the audit", test none: a comment. No user reads twice now; the comment says so and lists them, and that a file cut shorter makes a read a bus error.
- **text_items.rs:174-221 (`split_at_byte`, `push_part`, both `pub`):** the fast path copies raw bytes into inline items that :85 later trusts as UTF-8. That is sound only when `sep` is ASCII, which only the caller checks (rt_text.rs:95).
  - Add `assert!(sep.is_ascii())`, or make them `pub(crate)` and document the requirement.
  - Fixed 2026-11-28, "Require an ASCII separator to split text at a byte", test `runtime/native/src/text_items.rs` (`splitting_at_a_byte_inside_a_character_is_refused`, which failed before). `split_at_byte` asserts it (one compare a call), and `push_part`, private already, says what it needs.
- **rt_json_tape.rs:92-97 (`Doc::str`):** its soundness rests on `Builder::string`'s pointer-range test (rt_json_build.rs:51) and on `finish` receiving a byte-identical `base`. `Doc`'s fields are `pub`.
  - Make the fields private, and `debug_assert` the base length in `finish`.
  - Fixed 2026-11-28, "Keep a JSON document's fields private", tests `runtime/native/src/rt_json_build.rs` (`a_document_given_other_text_is_refused`, which failed before, and `a_document_reads_its_strings_from_its_text`). `Doc::new` is `pub(crate)`, for `Builder::finish` only.
- **lists.rs:104-127 (`room_for_limit`):** relies on `shrink_to` and `reserve_exact` giving exactly the capacity asked for. Std doesn't promise that. Rebuild the buffer exactly instead (part of (a) 1). Fixed 2026-11-26 with (a) 1: the buffer is made again with `Vec::with_capacity`, which std promises is exact.
- **rt_bytes.rs:230-231:** `unsafe fn crc32c_sse` has no `# Safety` doc ("the caller checked sse4.2").
  - Fixed 2026-11-28, "State the unclear safety arguments of the audit", test none: a comment.

### runtime/process

- **windows.rs:50-61 (`Tree::query<T>`) and parts_windows_procs.rs:265-290 (`each<T>`):** safe generic functions that `mem::zeroed::<T>()` a struct and let the OS write bytes into it. They are sound only when `T` is the struct that `class` or `level` names, and nothing ties the two together.
  - Make them `unsafe fn`, or map each class to its struct with a private trait.
  - `each` also leaks the buffer when `status != 0`.
  - Fixed 2026-11-26, "Tie each system query's class to its struct", test none: a wrong pairing no longer compiles, and the leak needs a failing `NetUserEnum`, which a test can't cause. A private trait gives each struct its class (`JobInfo`) or level (`Level`); `each` frees the buffer whatever the status.
- **windows.rs:118-141 (`resume`):** if the thread snapshot or the open fails, the child stays suspended, and `wait` blocks forever. Kill the job and return an error.
  - Fixed 2026-11-26, "End a program whose thread can't be resumed", test `runtime/process/src/windows.rs` (`a_program_whose_thread_isnt_resumed_is_an_error`, with a process id no process has). It didn't fail before: `resume` gave nothing to check. `start` now ends the job and fails.
- **parts_windows_more.rs:139-140:** `*(geometry.as_ptr() as *const DISK_GEOMETRY_EX)` dereferences a `Vec<u8>` pointer, which only promises alignment 1, as a struct holding an `i64`. That is formally misaligned UB, and the returned byte count `got` is unchecked.
  - Read the 8 bytes at `offset_of!` with `from_le_bytes`, as the code just above does.
  - Fixed 2026-11-26, "Read a disk's size as bytes at its place", test `runtime/process/src/parts_windows_more.rs` (`a_disks_size_is_read_from_bytes_at_any_alignment`, which also checks a short `got`). It didn't fail before: the misaligned read is UB that x86 doesn't show.
- **unix.rs:62-72 (`wait`):** if `wait4` fails with anything but EINTR, `status` stays 0, and the result is reported as exit 0 (a false success). Report -1.
  - Fixed 2026-11-26, "Report a failed wait for a program as -1", test `runtime/process/src/unix.rs` (`a_wait_that_fails_is_not_a_success`, Linux and macOS only: before the fix it gives 0).
- **acts_windows.rs:143-151 and registry.rs:178 (`wide`):** an interior NUL is not rejected, and act 3 (`remove_user`) skips the `user_name` check, so `remove_user("guest\0x")` deletes "guest".
  - Validate the name in act 3, or have `wide` reject NUL.
  - Fixed 2026-11-26, "Refuse a NUL in text for system calls", tests `runtime/process/src/registry.rs` (`text_for_a_system_call_never_holds_a_zero_before_its_end`) and `runtime/process/src/acts.rs` (`a_user_to_remove_never_holds_a_nul`); both check only the text, and nothing removes a user. Both were done: `wide` gives `None` for text holding a NUL, and act 3 refuses such a name with `Failed` on every system before any call. Act 3 doesn't apply `user_name`, as spec 14.25 says `remove_user` takes any name, for old accounts. The functions are new, so no test failed before.
- **parts_windows_net.rs:45-60:** `GetAdaptersAddresses` gets a fixed 32 KB buffer and no retry on ERROR_BUFFER_OVERFLOW (111). Hosts with many virtual adapters silently report none. Retry with the size the call returns.
  - Fixed 2026-11-26, "Ask again for the adapter list when it grows", test `runtime/process/src/parts_windows_procs.rs` (`the_adapter_list_is_asked_for_again_too`, with a fake call; the list now goes through the same `filled` as the IP helper's tables of (a) 7). No test failed before: the old code had no function to give a fake.
- **parts_windows_net.rs:97:** an `unsafe { utf16_at(..) }` with no SAFETY comment. It is sound; the same call at :109 has a comment.
  - Fixed 2026-11-26, "Merge the zero-ended text helpers", test none: a comment only.

## (c) Fine, counted per file

| file | sites |
|---|---|
| runtime/native: lib.rs (2 entry transmutes, the SIGPIPE ignore) | 3 |
| heap.rs (allocation, `data`, `slots`; outside the (b) note) | 9 |
| rc.rs (`free`, apart from (a) 1) | 1 |
| pool.rs | 7 |
| rt.rs (`text` takes only code-generator constants: cranelift codegen.rs:312, llvm stmt.rs:365; stack-limit slot) | 3 |
| rt_channels.rs (`Spin`/`Held`) | 3 |
| rt_workers.rs (`Body`: copied values) | 1 |
| rt_coroutines.rs (yielder) | 1 |
| crash_stack.rs | 12 |
| unwind_tables.rs (leaked for the program's life) | 4 |
| rt_stop.rs (the sigwait thread design; no async-signal-unsafe work in a handler) | 5 |
| rt_ptr.rs | 10 |
| rt_memory.rs | 19 |
| rt_clib.rs (`CString` rejects NUL; libraries never closed) | 9 |
| opaque.rs (the kind is checked before unwrapping; `Send + Sync` enforced) | 17 |
| small_blocks.rs | 21 |
| small_blocks/tests.rs | 7 |
| rt_gpu.rs | 2 |
| text.rs | 1 |
| text_items.rs | 4 |
| rt_json_read.rs | 4 |
| rt_json_checks.rs | 1 |
| rt_display.rs | 1 |
| display.rs | 1 |
| rt_map.rs (mmap/munmap pairing, Send/Sync) | 8 |
| table.rs | 1 |
| rt_exact.rs | 3 |
| runtime/process | 92 |
| runtime/gpu/pipeline.rs:45 (the kernel text and its `// loops end` line come only from the compiler or runtime constants; slice.rs builds its kernel from numbers) | 1 |

## Patterns that safe code, or a lint, could replace

- **Turn on clippy's `undocumented_unsafe_blocks`** (and `missing_safety_doc`) in `[workspace.lints.clippy]`. The "every unsafe has a `SAFETY:` comment" rule is then checked mechanically, including inside runtime/native's crate-wide allow.
  - Also consider replacing `#![allow(unsafe_code)]` in runtime/native/src/lib.rs with per-module allows, so the lint still flags unsafe in new modules.
- **`read_words`** (rt_files.rs): `vec![0u64; n]`, with no unsafe and no uninitialised memory.
- **`int_text`** (display.rs:95): `from_utf8(..).unwrap()` on 21 bytes costs nothing measurable.
- **Six closure-pointer transmutes:** one `closure_fn::<F>()` helper.
- **Duplicates in runtime/process:**
  - `utf16_at` (parts_windows_net.rs:23) and `text_at` (parts_windows_procs.rs:243) are identical; keep one next to `wide` in registry.rs.
    Fixed 2026-11-26, "Merge the zero-ended text helpers": one `text_at` in registry.rs; test none, as the code didn't change.
  - The `DISK_GEOMETRY_EX` cast can become byte reads.
  - `query<T>` and `each<T>` should be typed per class.
- **Redeclared `extern` blocks:** `calloc`/`free` (rt_ptr.rs:16) and `RtlAddFunctionTable` (unwind_tables.rs:29) could come from `libc` and `windows-sys`, which are already dependencies. The signatures were checked and match today.
- **Kept on purpose:**
  - `words_as_bytes` and rt_gpu's `as_bytes`: `bytemuck` would be a new dependency, which needs a decision record.
  - The inline-text `from_utf8_unchecked` calls: keep them for speed, but add `debug_assert!(from_utf8(..).is_ok())` so tests catch bad bytes from split, append or mapped data.
- **runtime/matrix:** checking the length up front makes the one `gemm` call's argument local and complete.
