# 9.6 Timeouts and cancellation

A task is **cancelled** when the function that spawned it returns while the task still runs (9.2), or by `task.cancel()`. Every kind of task can be cancelled (9.8). A task cancelled because its function returned stops at its next wait (9.7); a task that only computes runs its work to the end, as the function waits for it (9.2). Either way it was cancelled: its value is not given out (below). A task cancelled with `task.cancel()` stops at the first of these points: a wait, the end of a loop's round, or the start of a function call, so it stops even while it computes. Either way it ends there, as if every function it is in returned at once. What they hold is released, and their `Drop` cleanup runs: the innermost call's values first, and in each call the last made first, as when functions return (6.1). Nothing after that point runs. The tasks a cancelled task spawned are cancelled in turn, those of an arena (6.3) too, which are not waited out, even when the arena was already waiting for them at its end. Cancelling a task that has ended does nothing ([decision 0075](../../decisions/0075-cancelling-tasks.md)).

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

**Cleanup that must run however a task ends** (cancelled, failed or done) is a value whose type implements `Drop` (6.1). There is no `defer` or `on_cancel` block: one way covers every exit. A panic runs them too, as it stops the task (5.6). Each `drop` runs to its end: no cancel or time limit stops a wait in it, so a `drop` that waits long keeps the task that long (for a maintainer's review). The one exception is a cancelled `spawn process` task (9.8): its process ends at once, so no `drop` in it runs. A pool gives each borrower a guard, and the guard gives the slot back:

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

A task cancelled before it began stops at its first such point too: a spawned call at its start, so nothing of it runs, and a spawned block at its first wait, call or loop's round.

**A time limit at spawn** stops a task that may get stuck, even one that holds the turn (9.7) so nothing else can run to cancel it. `within d` after the spawned call or block gives it `d` to finish; then it stops at its next such point, as if cancelled, and `.wait()` on it fails with `timed out after 5000 ms`. A limit of 0 or less has passed at once. A limit is measured in real time: a test's frozen clock (14.4) doesn't move it. The tasks it spawns have its limit too, or their own when that is sooner, so a child that only computes can't hold it past its time (for a maintainer's review):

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

Cancelling is not an error: `catch` and `match` don't see it, so a task can't refuse to stop. `.wait()` on a task given `cancel()` while it ran fails with the error `the task was cancelled`: `t.cancel()`, then `t.wait() catch e => print(e)`, prints `the task was cancelled`. A task that has already ended is not cancelled by `cancel()`: `.wait()` gives its value, or its own error.

**A task's result stays in the function that spawned it.** When that function returns, its tasks are cancelled (9.2). So a `Task` that you return, or put in a list, a channel or a field, is a cancelled task for whoever gets it: `.wait()` on it fails with `the task was cancelled: the function or lambda that spawned it returned first`.

This is so even when the task's work had ended by then. Whether it ends in time can differ from run to run, and the program must do the same on every run.

- Waiting again fails the same way, in any task and with a time limit too.
- A result that a `.wait()` got before the function returned stays: waiting again gives it (9.1).
- A lambda is a function too. `xs.map(n => spawn f(n))` gives tasks that all fail, and the compiler warns about it (9.2).

Wait for tasks in the function that spawns them, or use `parallel_map` (9.3):

```kavach
fn start(n: Int) -> Task<Int> {
    spawn { n * 2 }
}

fn main() {
    const t = start(4)
    const n = t.wait() catch e => {
        print(e)                    // the task was cancelled: the function or lambda …
        -1
    }
    print(n)                        // -1
    print([1, 2, 3].parallel_map(x => x * 2))   // [2, 4, 6]
}
```

A wait can be given a time limit, a `Duration` (14.4), with `.timeout(d)` on `task.wait()`, `receive.take()`, `send.put(v)` and the network waits of [14.10](../14-standard-library/10-net.md#1410-stdnet). It waits at most `d`; then it stops waiting and fails with an error, `timed out after 5000 ms` (a network wait fails with `NetError.TimedOut`). A `.wait()` that timed out leaves the task running (it is still cancelled when its function returns); a `put` that timed out puts nothing.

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
