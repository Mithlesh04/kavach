# 9. Concurrency

Kavach runs many lightweight **tasks** at once. There is no `async`/`await`. Any function can wait on I/O, and the runtime runs other tasks while it waits.

Each section is a file of its own: new sections go at the end, with the next number.

| Section | File |
|---|---|
| 9.1 Tasks | [01-tasks.md](01-tasks.md) |
| 9.2 Structured: tasks never leak | [02-tasks-never-leak.md](02-tasks-never-leak.md) |
| 9.3 Doing many things at once | [03-doing-many-things-at-once.md](03-doing-many-things-at-once.md) |
| 9.4 Channels | [04-channels.md](04-channels.md) |
| 9.5 No data races | [05-no-data-races.md](05-no-data-races.md) |
| 9.6 Timeouts and cancellation | [06-timeouts-and-cancellation.md](06-timeouts-and-cancellation.md) |
| 9.7 Taking turns | [07-taking-turns.md](07-taking-turns.md) |
| 9.8 How tasks run | [08-how-tasks-run.md](08-how-tasks-run.md) |
| 9.9 A thread's priority | [09-thread-priority.md](09-thread-priority.md) |
| 9.10 Waiting on several channels | [10-select.md](10-select.md) |

## Open questions

- `select` over waits other than a channel's, such as a task's `.wait()` or a socket's read (9.10 takes only channels).
- `spawn process` of a generic function: refused for now, since the arguments and the result go between the processes as JSON. (`Bytes` go as base64 text, 2.12.)
- Closing a channel when its last `Sender` is gone, instead of with `close()`: when that happens differs between the interpreter and native code, which frees a variable after its last use.
- A `Tasks` and a value with `Drop` that end in the same block (9.2): native code ends the `Tasks` as its last holder lets go, and runs `drop` at the next statement's start, so when the `Drop` value ends first, native code may wait for the tasks before that `drop` runs, where the interpreter runs it first.
