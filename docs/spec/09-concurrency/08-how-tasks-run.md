# 9.8 How tasks run

Each `spawn` says how its task runs. With no word, the task is a coroutine ([decision 0069](../../decisions/0069-each-task-chooses-how-it-runs.md)):

```kavach
spawn handle(conn)            // a coroutine: the default
spawn thread read_sensor()    // a thread of its own
spawn cores render(frame)     // on any core of the machine
```

| Written | How the task runs | Best for |
|---|---|---|
| `spawn` | A coroutine on the thread of the task that spawned it: passing the turn needs no operating system ([decision 0048](../../decisions/0048-tasks-as-coroutines-per-core.md)) | Many tasks that mostly wait on each other, such as the stages of a pipeline passing values on |
| `spawn thread` | An operating-system thread of its own; native code may let it compute ahead on another core until its first effect (9.7) | A task that blocks inside a C library, or computes for long |
| `spawn cores` | On a worker thread per core, the next one in turn, started when the first such task is spawned | Heavy computing, spread over every core, and a server's task per connection (`http.serve` uses it, 14.11) |
| `spawn process` | An operating-system process of its own, running the program's code; the call's arguments and its result are copied in and out | Code Kavach can't check, such as a C or Python library that may hang: `cancel()` ends the process at once |

- `spawn`, `spawn thread` and `spawn cores` take the same things: a call or a block. Every kind, `spawn process` too, goes with or without `within` (9.6), and the task is a `Task<T>` either way.
- Every kind works out a call's arguments at the spawn (9.1). `spawn process` then copies them into the new process.
- `thread`, `cores` and `process` are words only right after `spawn`; anywhere else they are names like any other.
- `spawn process` takes a call of a function, not a block. Its arguments and its result must be values that can be copied out of the program: no `Shared` values, channels, tasks, functions or agents; the compiler says which one can't. What the task prints goes to the program's output, in turn like any task's. Cancelling it ends the process at once: it shares nothing, so nothing is left half-changed ([decision 0075](../../decisions/0075-cancelling-tasks.md)). The function's error comes out of `.wait()`, as any task's does, and so does a panic in it, as `panicked: <message> at <file>:<line>` (9.1). Starting a process takes milliseconds, so it is for long or risky work. A thread is never ended this way: one stopped in the middle of anything can leave what it shares half-changed.
- Every kind takes turns as 9.7 says, so whichever is chosen, a program prints the same: only its speed changes. A `spawn cores` task keeps a looser order, the one of [decision 0049](../../decisions/0049-tasks-on-all-cores-keep-the-programs-order.md): its own lines come out in the order it prints them, whole, and a line printed before a task sends a value, spawns a task or ends comes before what the receiver prints after that. Channels and `Shared` values work across cores: a value going through either is copied for the task that gets it, and `update` holds its value's lock (6.2). A channel made with `one_sender: true` hands over a value only its sender holds with no copy (9.4).
- Native code runs `spawn cores` tasks on every core: `run --native` and every `kavach build`, with LLVM or with Cranelift (`KAVACH_BACKEND=cranelift`, or a program LLVM doesn't build yet). The interpreter (`kavach run`) runs them on one core, in turn, and prints the same.
- A program has these workers only when code it can reach has a `spawn cores`. One in a function nothing calls, such as a server in a module the program loads for something else, costs nothing: reading a `Shared` value (6.2) stays free of the copy that tasks on several cores need.
- A `spawn cores` task that waits gives its worker to the other tasks there until it can go on, as a coroutine gives its thread: waiting for a task (`.wait()`), on a channel (`put`, `take`, `for`), for a timer or for the network. So a program may have many more waiting tasks than cores, such as a tree of tasks each waiting for its halves (a job system), and all of them finish. No counter type is needed for it: a task's `.wait()`, or a channel each job puts its result in, is the counter (for a maintainer's review). A task that waits inside a C call holds its worker: that is what `spawn thread` is for.

```kavach
fn sum(lo: Int, hi: Int) -> Int {
    if hi - lo <= 1000 {
        let total = 0
        for i in lo..hi {
            total += i
        }
        return total
    }
    const mid = (lo + hi) / 2
    const left = spawn cores sum(lo, mid)
    const right = spawn cores sum(mid, hi)
    (left.wait() catch 0) + (right.wait() catch 0)   // gives the worker away while it waits
}
```

- How tasks run is no setting of `kavach.toml`: `tasks =` there is an error that says to choose in the code.
