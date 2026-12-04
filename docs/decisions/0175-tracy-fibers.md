# 0175. Tracy's fibers: one row per task, with two `unsafe` calls

- **Status:** Accepted (a maintainer chose 2026-12-05)
- **Date:** 2026-12-05
- **Changes:** spec [14.12](../spec/14-standard-library/12-log.md#traces) (when built); `runtime/tracy`, `runtime/core/src/profiler.rs`, `runtime/native/src/rt_coroutines.rs`; adds an `unsafe` exception to `AGENTS.md` section 8; follows [decision 0123](0123-tracy-for-live-profiling.md)

## Context

`kavach run --tracy` and `kavach build --tracy` show every span live in the Tracy profiler ([decision 0123](0123-tracy-for-live-profiling.md), spec 14.12). Each span is a Tracy zone on its thread.

In native code, tasks are coroutines that take turns on one thread: the main task's thread, or a worker per core for `spawn cores` ([decision 0048](0048-tasks-as-coroutines-per-core.md), `runtime/native/src/rt_coroutines.rs`, `rt_workers.rs`). So the zones of several tasks share one row in Tracy. Zones nest on a row, so a span that ends while another task's span is open stays open in Tracy until that one ends. The row shows the wrong time for such spans, and no row shows what one task did.

Tracy has an answer: *fibers*. A thread says "I now run fiber X" (`___tracy_fiber_enter`) and "I stopped running it" (`___tracy_fiber_leave`). Tracy then shows each fiber as its own row, with its own zones, whichever thread ran it.

The crate Kavach already uses, `tracy-client` 0.18, has a `fibers` feature. It only builds Tracy's C++ client with `TRACY_FIBERS` and exports the two C functions through `tracy_client::sys`. It has no safe wrapper for them, so calling them needs `unsafe`. `unsafe` is denied in `runtime/tracy` today (AGENTS.md section 8), so decision 0123 left fibers for a decision of their own.

The interpreter needs nothing: it keeps a thread per task (decision 0048), so each task already has its own row. Native tasks that stay threads (spawned off the host, `rt_tasks.rs`) also have their own row.

## Decision

**A maintainer chose on 2026-12-05: native tasks that are coroutines show in Tracy as fibers, one row per task. `runtime/tracy` may make two `unsafe` calls for this, and no others.**

1. **The crate.** `runtime/tracy` (`kavach-runtime-tracy`), the only crate that talks to Tracy. Its `tracy-client` gets the `fibers` feature. No new dependency.
2. **The calls.** Only `tracy_client::sys::___tracy_fiber_enter(name)` and `tracy_client::sys::___tracy_fiber_leave()`, each in one small function with a `SAFETY:` comment. Every other Tracy call stays a safe one.
3. **Where tasks switch.** `kavach_runtime_core::profiler::Profiler` gets two more hooks: a task begins running on this thread, and it stopped. `resume` in `runtime/native/src/rt_coroutines.rs` calls them around `hosted.co.resume(())`: enter task `t`'s fiber just before, leave just after. That is the one place a coroutine starts or stops running, on the host thread and on each worker alike.
4. **Zones follow the task.** A zone begun in a fiber must end in that fiber. Spans already begin and end in the same task, so `runtime/tracy` keeps its stack of open zones per task, not per thread. Zones then nest only within their own task, and the workaround that holds a zone open under another task's zone goes away for coroutines.

### Why the calls are safe

- **The name lives for the rest of the program.** Tracy keeps only the pointer. It identifies the fiber by that address, and reads the text later, when the viewer asks for it, maybe after the task has ended. So each name is a null-terminated string (`"task 7"`, from the task's id) made once and never freed: a `&'static CStr`, kept in a table by task id so a task always passes the same pointer and two tasks never share one.
- **Enter and leave pair up on each thread.** Both run on the thread that resumes the coroutine, enter just before `resume` and leave just after. Only the host or a worker resumes a coroutine; a coroutine never resumes another, so fibers never nest. `resume` always returns: a task's panic is caught inside its body (`rt_tasks.rs`, [decision 0065](0065-a-panic-stops-only-its-task.md)), so a leave always follows its enter. Between them, the thread makes no other fiber call.
- **Only with Tracy running.** With `manual-lifetime`, calling Tracy before its client starts is undefined. The hooks exist only after `start` has started the client, and each call first checks `Client::running()`, as the zone calls already do.

### Off unless profiling is turned on

- A program built without `--tracy` doesn't link `runtime/tracy` at all (decisions 0024 and 0123), so it holds neither the calls nor Tracy's client.
- Without a profiler, the switch costs one check of an empty `OnceLock`, as each span does today.

## Consequences

- Each task has its own row in Tracy, with exact times for every span, also when many tasks share a core.
- `runtime/tracy` has `unsafe` code: two calls, each with a `SAFETY:` comment. **When the code lands, AGENTS.md section 8 must name this exception** (the coordinator edits AGENTS.md).
- A program built with `--tracy` keeps one small name per task that ran, until it ends. A server with millions of short tasks grows by a few bytes per task while profiled.
- Tracy's client built with `TRACY_FIBERS` spends a little more on each zone. Only `--tracy` programs pay it.
- Spec 14.12 changes when this is built: each task's spans show on its own row in native code, and its sentence on zones that stay open applies only to tasks that aren't coroutines.

## Alternatives considered

- **Tasks merged into their thread's row** (today's behaviour): no `unsafe`, but spans of tasks that take turns interleave on one row, a span can show longer than it ran, and no row shows one task. Rejected by the maintainer's choice.
- **The calls in `runtime/native`**, which may already use `unsafe`: it would spread Tracy over two crates, and widen an exception that is about the runtime's memory. Rejected: all of Tracy stays in `runtime/tracy`, and the new exception is two named calls.
- **Waiting for a safe fiber API in `tracy-client`:** there is none in 0.18, and no date for one. Rejected for now; if one comes, the two `unsafe` calls give way to it and the exception goes.
- **Naming each fiber with text that is freed when the task ends:** Tracy may read the name after that, so it would read freed memory. Rejected.
