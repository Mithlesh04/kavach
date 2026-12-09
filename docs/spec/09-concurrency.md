# 9. Concurrency

Kavach runs many lightweight **tasks** at once. There is no `async`/`await`. Any function can wait on I/O, and the runtime runs other tasks while it waits.

## 9.1 Tasks

`spawn` starts a task and returns a `Task<T>`. `.wait()` gets its result.

```kavach
fn load_dashboard(user_id: Int) -> Dashboard ! Error uses Net {
    const profile = spawn fetch_profile(user_id)
    const orders = spawn fetch_orders(user_id)

    Dashboard(
        profile: try profile.wait(),
        orders: try orders.wait(),
    )
}
```

Both fetches run at the same time.

`spawn` takes the call right after it, so `spawn count(i) * 10` is `(spawn count(i)) * 10`, a task times a number, and a compile error. Write the arithmetic inside the call (`spawn count(i * 10)`), or multiply what `.wait()` gives.

**The call's arguments are worked out at the spawn**, as Go's `go f(x)` does. In `spawn f(a, b)` and `spawn x.m(a, b)`, the spawning code works out the arguments `a` and `b`, and the value `x` the method is called on, in the order they are written. A function worked out from an expression is worked out there too, first: in `spawn handler_for(kind)(job)`, `handler_for(kind)` and then `job`. Then the new task makes the call with those values. So a task gets only what its call is given: `spawn cores total(xs[:1000])` copies a thousand items into the task, not all of `xs`.

```kavach
fn total(xs: [Int]) -> Int {
    xs.sum(x => x)
}

fn show(xs: [Int], i: Int) {
    const t = spawn total(xs[:i])           // the task gets i items, not all of `xs`
    print(t.wait() catch 0)
    const _u = spawn total([xs[i]])         // i = 3: panics here, in `show`, not in the task
}

fn main() {
    show([1, 2, 3], 3)      // prints 6, then panics: index 3 is out of range
}
```

What is worked out at the spawn is part of the spawning code:

- A panic in it happens there, at the spawn's line, and no task starts.
- A `try` in an argument passes the error on from the spawning function, as anywhere else in it. An error of the call itself comes out of `.wait()`.
- `within d` (9.6): `d` is worked out at the spawn too, after the arguments.

Everything else runs in the task: the call itself (its default arguments and its body), and a spawned expression that is not a call, such as a block. To work an argument out inside the task, spawn a block: `spawn { total(xs[:1000]) }`. Three kinds of call or part are worked out in the task as well:

- A call through `?.` (2.7), all of it: its arguments are worked out only when there is a value.
- A call with a time limit, `x.timeout(d)` (9.6), all of it: it is one wait.
- An `inout` argument (3.9), and the list, dict or set a changing method such as `push` is called on (2.2): these are places, not values, and the task changes its own copy of them.

A spawned block reads copies of the outside variables it uses, taken at the spawn (9.5). When it reads a record only through its fields, as `r.flag` or `r.at.line`, only those fields are copied: a block that reads one field of a record holding a million items doesn't copy the items. What the task sees is the same.

The spawned code can fail without `try`: its error comes out of `.wait()`, which gives `T ! Error`. Above, a failed `fetch_profile` makes `try profile.wait()` pass the error on. A task's value or error stays in the `Task` until it is read; `.wait()` can be called again and gives the same.

**A `Drop` value a task gave** is one value with each copy `.wait()` gave, so its `drop` runs once. Like any value, it drops when the last holder's block ends ([6.1](06-memory.md#61-level-1-automatic)): the block that holds the `Task` and the copies, even an inner one, such as an `if` or a loop's round. A copy moved out of that block, returned or kept in a variable outside it, keeps the value alive there. A task still running when its `Task` is let go of hands its value over later; that value drops when the function that spawned the task lets go of it (9.2).

```kavach
type Guard: Drop {
    name: String

    fn drop(self) uses Console {
        print(`drop {self.name}`)
    }
}

fn make(name: String) -> Guard {
    Guard(name: name)
}

fn main() ! Error {
    const yes = true
    if yes {
        const t = spawn make("a")
        const g = try t.wait()
        print(`got {g.name}`)
    }                               // `t` and `g` end here
    print("after the if")
}
// got a
// drop a
// after the if
```

**An error nobody reads is not lost** ([decision 0075](../decisions/0075-cancelling-tasks.md)). An error in a task never stops the program. But when a task that failed is let go of and no `.wait()` read its error, the error is printed to standard error, with where the task was spawned. That happens when the function that spawned it returns (9.2), or, for a `Task` handed out of that function, when the last holder lets it go. The program goes on, and its exit code doesn't change:

```kavach
fn risky() -> Int ! Error {
    fail Error("disk full")
}

fn main() {
    const _t = spawn risky()
    print("main goes on")
}
// main goes on
// on standard error: error in a task nobody waited for: disk full (spawned at main.kav:6)
```

When the program ends early instead, by a stop (Ctrl+C), a panic or `cli.exit`, such errors are still printed, by the interpreter (`kavach run`) and native code alike; on a stop, in the order their tasks failed. They show in their plain form, without calling a `Display` the error's type gives: that code may need state the stop has already let go of (a maintainer's review, 2026-11-28). Each shows the text it had when its task failed, kept from that moment: as the program ends, another thread may be letting go of the task, and of its error with it (a maintainer's choice, 2026-12-06).

A `spawn` on a line of its own starts a task nobody waits for, as `go f()` does in Go: `spawn serve(app)` is the same as `const _t = spawn serve(app)`. The task is still cancelled when the function that spawned it returns (9.2), and an error in it is still printed. A `Task` kept in a name that is never used gets a warning (1.4); a name starting with `_`, as above, says nobody waits for it on purpose and silences the warning.

A panic (5.6) stops only the task it happens in. It is printed when it happens, `panic: <message>` and its place, and `.wait()` on that task fails with an error whose message is `panicked: <message> at <file>:<line>` ([decision 0065](../decisions/0065-a-panic-stops-only-its-task.md)). When that error ends `main`, the program's last line doesn't print it again: it says `error: the panic above ended the program`. A panicked task nobody waits for prints its panic only once too: it isn't printed again as an error nobody read (above). A panic in the main task ends the program (5.8). A panic inside the function of a `Shared` value's `update` (6.2) leaves the value as it was, and other tasks can go on using it.

```kavach
const task = spawn [1, 2][5]        // not a call: it all runs in the task
const n = task.wait() catch e => {
    print(`{e}`)   // panicked: index 5 is out of range: the list has 2 items at main.kav:1
    0
}
```

## 9.2 Structured: tasks never leak

A task cannot outlive the function that spawned it. When that function returns, any task still running is cancelled (9.6) and waited for. No task keeps running in the background unless you deliberately hand it to a long-lived owner such as an agent.

If one task fails and the error is passed on with `try`, its sibling tasks are cancelled.

A task that has ended is let go of while the function that spawned it still runs, so a loop that spawns a task for each request (a server) does not grow without end. A program that kept the task's handle can still `.wait()` for its result.

## 9.3 Doing many things at once

```kavach
const pages = urls.parallel_map(url => download(url), max: 10)
```

`parallel_map` runs the function on each item in a task of its own, at most `max` tasks at a time, and returns the results in the original order. Each task runs as `spawn thread` makes it (9.8), so in an LLVM build (`kavach build`) the items compute on several cores at once. Without `max` (or with 0), every task starts at once. Before it starts the task for item `i`, it waits for the task of item `i - max`, so the turns (9.7) are the same on every run.

Given a function that can fail, `parallel_map` fails with the first error in the items' order (5.2). A panic in an item's task is printed when it happens, as any task's is (9.1), and is then a panic where `parallel_map` was called: the call can't fail by its type, so there is no error to give back. Its message is "an item of `parallel_map` panicked:", then the task's message and where it happened. Rust's Rayon and Java's parallel streams pass a task's panic on the same way.

```kavach
const halves = [4, 0, 2].parallel_map(n => 8 / n)
// panic: division by zero
// panic: an item of `parallel_map` panicked: division by zero at main.kav:1
```

## 9.4 Channels

Channels pass values between tasks. `Channel<T>(capacity: n)` gives its two ends, a `Sender<T>` and a `Receiver<T>`:

```kavach
const (send, receive) = Channel<Order>(capacity: 100)

spawn {
    for order in incoming_orders() {
        send.put(order)
    }
    send.close()
}

for order in receive {
    process(order)
}
```

| Method | Does |
|---|---|
| `send.put(v)` | Adds `v`. When the channel already holds `capacity` values, it waits until one is taken. Putting into a closed channel panics (`` `put` into a closed channel ``), and so does putting into one whose receivers are all gone, as nobody could ever take the value (`` `put` into a channel whose receivers are all gone ``). A `put` waiting for room panics when the last receiver goes. |
| `send.try_put(v) -> Bool` | Adds `v` if the channel has room and gives `true`; when it is full or closed, or its receivers are all gone, gives `false` at once and `v` is let go. It never waits, so one slow taker can't hold up a task that sends to many. |
| `send.close()` | No more values will come. Values already in the channel can still be taken. Closing it again does nothing. |
| `receive.take() -> Taken<T>` | The next value, in the order they were put, as `Taken.Item(value)`. It waits while the channel is empty, and gives `Taken.Closed` once the channel is closed and empty. |
| `receive.try_take() -> T?` | The next value if one is there; `none` at once when the channel is empty, or closed and empty. It never waits, so a task that has other work, such as drawing a window's frames, can look for messages between its steps. |

`Taken<T> = Item(value: T) | Closed` keeps a value and the channel's end apart, even when the values are optional: a `Channel<Order?>` can carry `none`, and `none` taken is `Item(value: none)`, not `Closed` ([decision 0097](../decisions/0097-take-gives-taken.md)).

```kavach
match receive.take() {
    Taken.Item(order) => process(order),
    Taken.Closed => print("no more orders"),
}
```

```kavach
if let message = inbox.try_take() {
    handle(message)
}
draw_frame()
```

As optionals don't nest (2.7), a `none` that `try_take` gives on a `Channel<Order?>` may be a `none` that was put, or no value at all; `take()` keeps the two apart (for a maintainer's review).

`for v in receive` takes values until `take()` gives `Closed`. Waiting in `put` and `take` is waiting in the sense of 9.7: other tasks run meanwhile, and tasks waiting on one channel go on in the order they started waiting. If every task waits and none can go on (a receiver whose sender never closes, say), the program panics: `every task is waiting for another one (a deadlock)`.

`capacity` must be at least 1. As with a count in 4.9, one below 1 is a compile error when written as a number (or a `const` set to one), and a panic when worked out while running: `Channel<Int>(capacity: 0)` doesn't compile. Copies of an end share the channel, like `Shared` (6.2).

A receiver is gone once nothing holds it: every copy of the `Receiver` was let go, as when the task that held it ended. A task that sends to many, such as a chat room's, sees at once that a member left, since `try_put` gives `false`:

```kavach
members = members.filter(m => m.try_put(message))    // drops members that left, and those too slow to keep up
```

## 9.5 No data races

Values are values (chapter 6), so a task always works on its own copy. The only way for tasks to change the same thing is `Shared<T>`, which locks automatically:

```kavach
const visits = Shared(0)
urls.parallel_map(url => {
    visits.update(n => n + 1)
    http.get(url)
})
```

The compiler rejects code that could create a data race. There is no "remember to lock".

## 9.6 Timeouts and cancellation

A task is **cancelled** when the function that spawned it returns while the task still runs (9.2), or by `task.cancel()`. Every kind of task can be cancelled (9.8). A task cancelled because its function returned stops at its next wait (9.7): a task that only computes finishes its work first. A task cancelled with `task.cancel()` stops at the first of these points: a wait, the end of a loop's round, or the start of a function call, so it stops even while it computes. Either way it ends there, as if every function it is in returned at once. What they hold is released, and their `Drop` cleanup runs; nothing after that point runs. The tasks a cancelled task spawned are cancelled in turn. Cancelling a task that has ended does nothing ([decision 0075](../decisions/0075-cancelling-tasks.md)).

```kavach
fn main() {
    const counting = spawn {
        let n = 0
        while true {        // never waits
            n += 1
        }
    }
    counting.cancel()       // stops it all the same
    print("stopped")
}
// stopped
```

A cancel always wins: no code can put it off. Nothing is left half-done all the same:

- Inside `Shared.update` (6.2), the task stops once the update's function returns, so the value is never half-changed.
- An agent's event that is cut short stays unfinished in its journal and runs again after a restart (8.5).
- A durable write (`fs.write_durable`, 14.3) is all there or not at all, as after a crash.

**Cleanup that must run however a task ends** (cancelled, failed or done) is a value whose type implements `Drop` (6.1). There is no `defer` or `on_cancel` block: one way covers every exit. A panic runs them too, as it stops the task (5.6). The one exception is a cancelled `spawn process` task (9.8): its process ends at once, so no `drop` in it runs. A pool gives each borrower a guard, and the guard gives the slot back:

```kavach
type Slot: Drop {
    pool: Shared<Int>       // free slots

    fn drop(self) {
        const _ = self.pool.update(n => n + 1)
    }
}

fn take(pool: Shared<Int>) -> Slot {
    const _ = pool.update(n => n - 1)
    Slot(pool: pool)
}

const pool = Shared(2)
const worker = spawn {
    const _slot = take(pool)
    time.sleep(1.hours)         // cancelled while it waits
}
worker.cancel()
worker.wait() catch _ => {}     // it ended, cancelled
print(pool.get())               // 2: the slot came back
```

**A time limit at spawn** stops a task that may get stuck, even one that holds the turn (9.7) so nothing else can run to cancel it. `within d` after the spawned call or block gives it `d` to finish; then it stops at its next such point, as if cancelled, and `.wait()` on it fails with `timed out after 5000 ms`:

```kavach
const result = spawn search(board) within 5.seconds
const best = result.wait() catch e => {
    print(e)        // timed out after 5000 ms
    fallback
}
```

Only a program that calls `cancel()` or gives a time limit somewhere gets these checks; others pay nothing. A counted loop whose body runs straight through (no call and no inner loop) gets none: it ends anyway, and it stays a loop the compiler can vectorize or run on all cores.

```kavach
use std.time

fn watch() {
    const _ticker = spawn {
        for tick in time.every_ms(100) {
            print(`tick {tick}`)
        }
    }
    time.sleep_ms(350)
}   // `_ticker` is cancelled here: it stops at its next round

fn main() {
    watch()
    print("watching stopped")
}
// tick 0
// tick 1
// tick 2
// watching stopped
```

Cancelling is not an error: `catch` and `match` don't see it, so a task can't refuse to stop. `.wait()` on a task cancelled before it ended (one given `cancel()` while it ran, or a `Task` handed out of the function that spawned it) fails with the error `the task was cancelled`: `t.cancel()`, then `t.wait() catch e => print(e)`, prints `the task was cancelled`. A task that has already ended is not cancelled: `.wait()` gives its value, or its own error.

A wait can be given a time limit, a `Duration` (14.4), with `.timeout(d)` on `task.wait()`, `receive.take()`, `send.put(v)` and the network waits of [14.10](14-standard-library/10-net.md#1410-stdnet). It waits at most `d`; then it stops waiting and fails with an error, `timed out after 5000 ms` (a network wait fails with `NetError.TimedOut`). A `.wait()` that timed out leaves the task running (it is still cancelled when its function returns); a `put` that timed out puts nothing.

```kavach
const page = try fetch.wait().timeout(5.seconds)
const next = receive.take().timeout(200.ms) catch e => Taken.Closed
```

**A time limit on any other call.** `.timeout(d)` works on any call, not only on the waits above: `download(url).timeout(5.seconds)`. The call then runs as a spawned task with a time limit, and the caller waits for it: `x.timeout(d)` is `(spawn x within d).wait()`. So everything a spawned call may and may not do (9.1, 9.5) holds for it, and so do the rules of `within`:

- `d` is worked out first, then the call's arguments (9.1). Then the call runs, with `d` to finish.
- If the call ends in time, `.timeout` gives what it gave: its value, or its error.
- It is a wait, so the function given to `Shared.update` can't have one (6.2).
- If `d` passes first, the call's work stops at its next stop point: a wait (it ends at the limit, except a file call on the pool of 9.7, which finishes first), the start of a function call, or the end of a loop's round. Everything inside the call returns at once, its `Drop` cleanup runs, and the tasks it spawned are cancelled. Then `.timeout` fails with `timed out after 5000 ms`. The caller goes on.
- It gives `T ! Error`, as `.wait()` does: an error of the call comes out as an `Error` too, and so does a panic in it (5.6). The time limit's error is the one `.wait()` gives for a task that ran out of time, `timed out after 5000 ms`, as for the waits above.
- The call works on copies of what it reads, as any task does (9.5). So a call that changes a place can't be given a time limit: one with an `inout` argument (3.9), or a changing method such as `push` called on a list, dict or set (2.2). The task would change only its own copy, so this is a compile error that says so. Give the value back instead: `const fixed = fix(xs).timeout(d)`.

Code between two stop points runs on to the next one. Kavach puts a stop point at the end of each loop's round, so a loop that never calls or waits stops all the same. The one loop without them is a counted loop whose body runs straight through (no call and no inner loop): it ends anyway. Inside `Shared.update`, the work stops once the update's function returns (6.2). So a call may end a little after `d`, never before.

```kavach
fn spin() -> Int {
    let n = 0
    while true {            // a stop point at each round
        n = n % 1000 + 1
    }
    n
}

fn main() {
    const n = spin().timeout(50.ms) catch e => {
        print(e)            // timed out after 50 ms
        0
    }
    print(n)                // 0
}
```

A type with a method of its own named `timeout` keeps it: `.timeout` on a call whose value has such a method calls that method.

## 9.7 Taking turns

Tasks take turns in an order the language defines, so a program prints the same every time it runs, whether it is interpreted or built:

- `spawn` makes the new task ready. The task that spawned it keeps running.
- A task runs until it **waits**: for another task (`.wait()`, or a function that spawned tasks returning, 9.2), for time (`time.sleep_ms`, a round of `time.every_ms`), for a channel (9.4), a socket, or a file (below). Then the task that became ready first runs. Tasks that became ready at the same time run in the order they were made ready: two sleeps that end together, in the order they began.
- A waiting task becomes ready when what it waits for happens. When no task is ready, the program waits for the earliest of them.
- A sleep counts from when its task became ready, not from when the machine got round to running it: a sleeping task becomes ready at its time, and a task that waited for its turn has that wait taken off its next sleep. So a busy machine can't change the order.

```kavach
use std.time

fn report(name: String, ms: Int) -> String {
    time.sleep_ms(ms)
    print(`{name} done`)
    name
}

fn main() ! Error {
    const slow = spawn report("slow", 200)
    const fast = spawn report("fast", 100)
    print("both started")
    print(`{try slow.wait()} and {try fast.wait()} are back`)
}
// both started
// fast done
// slow done
// slow and fast are back
```

The two sleeps overlap, so `main` takes about 200 ms, not 300.

A sleep that is already over when it starts, because its task waited for its turn longer than the sleep, makes the task ready at the sleep's end, not now. So it runs before the tasks that became ready after that time, even ones already waiting for their turn (a maintainer chose this, 2026-12-04):

```kavach
use std.time

fn report(name: String, ms: Int) {
    time.sleep_ms(ms)
    print(`{name} done`)
}

fn main() ! Error {
    const slow = spawn report("slow", 300)
    const fast = spawn report("fast", 100)
    compute_for_ms(400)    // never waits: both sleeps are over before they start
    try slow.wait()
    try fast.wait()
}
// fast done
// slow done
```

Turns fix the order of what tasks do that others can see, not when they compute. For a task spawned with `spawn thread` (9.8), an LLVM build (`kavach build`, decision 0018) lets a new task compute ahead, on another core, until its first such effect (printing, files, channels, a `Shared` value's `get`, `set` or `update`, spawning, waiting, a panic, ending), which then waits for its turn ([decision 0020](../decisions/0020-tasks-take-turns.md)). Values are copied into a task (9.5), so this changes no program's results, only how fast it runs.

A task computes ahead only before its first effect. From then on it computes only while it holds its turn, like any task. So a stage of a pipeline doesn't go on to its next value on another core while the next stage works on the one it put: a `put` with room is no wait (9.4), so the stage keeps its turn, and what it computes and prints after the `put` comes before what the taker prints, until the stage waits (a maintainer chose this, 2026-12-06):

```kavach
fn main() {
    const (send, receive) = Channel<Int>(capacity: 1)
    const _stage = spawn thread {
        for i in 1..=2 {
            print(`making {i}`)
            send.put(i)
            print(`put {i}`)
        }
        send.close()
    }
    for n in receive {
        print(`took {n}`)
    }
}
// making 1
// put 1
// making 2      (then `put(2)` waits for room)
// took 1
// put 2
// took 2
```

Most of `std.fs`'s calls are waits too (14.3):

- the calls on a whole file or a folder: `read_text`, `read_bytes`, `write_text`, `write_bytes`, `write_durable`, `append_text`, `exists`, `list`, `remove` and `create_dir`;
- the calls on a file's details, moves and links: `info`, `set_read_only`, `set_permissions`, `set_owner`, `rename`, `copy`, `copy_all`, `remove_all` and `symlink`;
- a file read at any offset: `fs.open`, and its reader's `read_at` and `size` (`read_at` with `from_end: true` waits twice: for the size, then for the read);
- a writer's `fs.create_writer` and `finish`.

The call runs on a small pool of threads the runtime keeps, and its task waits for it while other tasks take their turns, so a slow disk, a network drive or a pipe holds up only the task that uses it (a maintainer chose a pool of threads over io_uring and IOCP, 2026-12-06). The tasks that are ready when the call starts take their turns first, however quick the call, so the order doesn't hang on the disk's speed:

```kavach
use std.fs

fn main() ! Error {
    const _other = spawn {
        print("the other task runs")
    }
    try fs.write_text("notes.txt", "hello")
    print(try fs.read_text("notes.txt"))
}
// the other task runs
// hello
```

What it costs:

- Each such call goes to another thread and back, some microseconds, once the program has spawned a task. A program without tasks makes the call on its own thread.
- A task that computes for long without waiting holds up a task whose file call is done, as it holds up one whose sleep is over.
- A cancel or a time limit (9.6) doesn't end the wait: the call finishes, and the cancel counts at the task's next wait.
- Inside `Shared.update`, where a task never waits (6.2), the call runs at once and keeps the turn.
- The other file calls still keep the turn while they work: streamed reads (`fs.lines`, `fs.chunks`), where a trip to another thread for each line would cost more than the read; a writer's `write` and `write_text`, which gather the data in memory and write it 64 KB at a time; `fs.map`, whose pages load from the disk only when they are read, which no pool can wait for; `fs.watch` and its watcher; console input (`io.read_line`, 14.6); and the interpreter's recorded and replayed reads (10.18).

## 9.8 How tasks run

Each `spawn` says how its task runs. With no word, the task is a coroutine ([decision 0069](../decisions/0069-each-task-chooses-how-it-runs.md)):

```kavach
spawn handle(conn)            // a coroutine: the default
spawn thread read_sensor()    // a thread of its own
spawn cores render(frame)     // on any core of the machine
```

| Written | How the task runs | Best for |
|---|---|---|
| `spawn` | A coroutine on the thread of the task that spawned it: passing the turn needs no operating system ([decision 0048](../decisions/0048-tasks-as-coroutines-per-core.md)) | Many tasks that mostly wait on each other, such as the stages of a pipeline passing values on |
| `spawn thread` | An operating-system thread of its own; an LLVM build (`kavach build`) lets it compute ahead on another core until its first effect (9.7) | A task that blocks inside a C library, or computes for long |
| `spawn cores` | On a worker thread per core, the next one in turn, started when the first such task is spawned | Heavy computing, spread over every core, and a server's task per connection (`http.serve` uses it, 14.11) |
| `spawn process` | An operating-system process of its own, running the program's code; the call's arguments and its result are copied in and out | Code Kavach can't check, such as a C or Python library that may hang: `cancel()` ends the process at once |

- `spawn`, `spawn thread` and `spawn cores` take the same things: a call or a block, with or without `within` (9.6), and the task is a `Task<T>` either way.
- Every kind works out a call's arguments at the spawn (9.1). `spawn process` then copies them into the new process.
- `thread`, `cores` and `process` are words only right after `spawn`; anywhere else they are names like any other.
- `spawn process` takes a call of a function, not a block. Its arguments and its result must be values that can be copied out of the program: no `Shared` values, channels, tasks, functions or agents; the compiler says which one can't. What the task prints goes to the program's output, in turn like any task's. Cancelling it ends the process at once: it shares nothing, so nothing is left half-changed ([decision 0075](../decisions/0075-cancelling-tasks.md)). The function's error comes out of `.wait()`, as any task's does, and so does a panic in it, as `panicked: <message> at <file>:<line>` (9.1). Starting a process takes milliseconds, so it is for long or risky work. A thread is never ended this way: one stopped in the middle of anything can leave what it shares half-changed.
- Every kind takes turns as 9.7 says, so whichever is chosen, a program prints the same: only its speed changes. A `spawn cores` task keeps a looser order, the one of [decision 0049](../decisions/0049-tasks-on-all-cores-keep-the-programs-order.md): its own lines come out in the order it prints them, whole, and a line printed before a task sends a value, spawns a task or ends comes before what the receiver prints after that. Channels and `Shared` values work across cores: a value going through either is copied for the task that gets it, and `update` holds its value's lock (6.2).
- Only an LLVM build (`kavach build`, decision 0018) runs `spawn cores` tasks on every core today. Other runs run them on one core, in turn, and print the same: `kavach run`, `run --native`, and a program `kavach build` makes with Cranelift (`KAVACH_BACKEND=cranelift`, or a program LLVM doesn't build yet).
- How tasks run is no setting of `kavach.toml`: `tasks =` there is an error that says to choose in the code.

## Open questions

- `select` over several channels: syntax and whether it is needed in v1.
- `spawn process` of a generic function: refused for now, since the arguments and the result go between the processes as JSON. (`Bytes` go as base64 text, 2.12.)
- Closing a channel when its last `Sender` is gone, instead of with `close()`: when that happens differs between the interpreter and native code, which frees a variable after its last use.
