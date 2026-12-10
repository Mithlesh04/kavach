# 0226. `select` over several channels

- **Status:** Accepted (a maintainer, 2026-12-10)
- **Date:** 2026-12-10

## Context

A task that listens to several channels (orders and a quit signal, a game's input and its network) had no way to wait on all of them at once: `take()` waits on one, and `try_take()` in a loop with a sleep either burns a core or answers late. Spec 9 listed `select` as an open question. The to-do's "Concurrency complete" item (Phase 2) asks for it.

Kavach's own rules shape the answer: a program prints the same on every run (9.7, decision 0020), `take()` gives `Taken<T>` so a closed channel is a value, not an error (decision 0097), and new syntax stays small.

How others do it:

- **Go** `select`: `case v, ok := <-ch:`, `case ch <- v:`, `default:`; a ready case is picked at random; a closed channel is always ready, so a loop sets the channel to `nil` to stop selecting on it.
- **Rust, Tokio** `select!`: `pattern = future => body`; a result that doesn't match its pattern disables that branch; `else` runs when every branch is disabled; `biased;` tries branches in order, otherwise at random.
- **Rust, crossbeam** `select!`: `recv(r) -> msg => …`, `send(s, v) -> res => …`, `default(timeout) => …`; a closed channel is ready with an error.
- **Kotlin** `select { ch.onReceive { … }; onTimeout(ms) { … } }`; biased to the first clause.

## Decision

- `select { arms }` is an expression. An arm is `p = receive.take() => …`, `receive.take() => …`, `send.put(v) => …`, `after d => …` or `else => …` (spec 9.10).
- The channels, the `put` values and `after`'s duration are worked out once, at the start, in the order written.
- Arms are tried in the order written; the first that can go on runs, and only it takes or puts. When none can, the task waits until one can and tries again.
- An arm whose pattern is `Taken.Item(…)` is left out once its channel is closed and empty, as Tokio's are; `else` runs when every arm is left out, and a `select` without `else` panics then.
- `after d` runs when `d` passes first; `after 0.ms` is Go's `default`.
- `select` and `after` are contextual words (spec 1.6), not keywords.
- Only channels for now; other waits (a task's `.wait()`, a socket) stay an open question.

## Consequences

- A server loop, a game's event loop and a pipeline merging two feeds are each one `select`, in the interpreter and native code alike.
- The order written decides between ready arms. That keeps every run the same, but a busy channel written first keeps the arms after it waiting; the spec says to write first the arm that should win.
- Native code needs a way to wait on several channels: a task notes itself as a waiter on each and parks once; whichever channel wakes it, it takes itself off the others.

## Alternatives considered

- **Pick a ready arm at random** (Go): fair, but a program would print differently from run to run, against 9.7.
- **Go's `default` arm** for "nothing is ready": `after 0.ms` does the same with no extra arm kind, and leaves `else` free for "every channel is closed", which a merge loop needs.
- **A closed channel stays ready, as in Go and crossbeam:** a loop over two channels spins on the first one closed. Go's fix, a `nil` channel, has no place in Kavach's types.
- **A library function**, such as `tasks.select([a, b])`: the channels' item types differ, so it would need a common type, and the arms' bodies couldn't `break` the loop around them.
- **`select` as a keyword:** simpler to parse, but it would take a name programs may use; `select` is a word only before `{`.
