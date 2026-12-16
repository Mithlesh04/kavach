# 9.2 Structured: tasks never leak

A task cannot outlive the function that spawned it. When that function returns, any task still running is cancelled (9.6) and waited for; the values of the function's block drop before that (6.1), its parameters after. A lambda is a function too (3.3): a task it spawns is cancelled when the lambda returns, so `xs.map(n => spawn f(n))` gives tasks that were all cancelled (9.6). No task keeps running in the background unless you deliberately hand it to a long-lived owner such as an agent.

If one task fails and the error is passed on with `try`, its sibling tasks are cancelled.

A task that has ended is let go of while the function that spawned it still runs, so a loop that spawns a task for each request (a server) does not grow without end. A program that kept the task's handle can still `.wait()` for its result.

**Two warnings for work that is lost** (code `check`, 13.6). Each names what to write:

- **A lambda that gives back a task it spawned.** The task is cancelled when the lambda returns, so `.wait()` on it always fails. `parallel_map` (9.3) is what `ids.map(id => spawn load(id))` is meant to be.
- **A task nobody waits for, in a function that ends without waiting.** Such a task runs only up to its first wait, where it is stopped. The warning comes only where the compiler sees both: the task surely waits (`time.sleep`, or a request of `std.http`, outside any branch, in a spawned block, a spawned call or a spawned function's body; or it is `time.after`'s), and nothing after the `spawn` could wait, so it holds no call but `print`, a type's or another `spawn`'s, and no loop. A task meant to run in the background, such as a ticker beside a server, gets none. Naming it `_` doesn't silence this one: nothing of the work after the wait is ever done.

```kavach
use std.time

fn send(to: String) {
    time.sleep(1.seconds)
    print(`sent to {to}`)
}

fn double(n: Int) -> Int {
    n * 2
}

fn main() {
    const tasks = [1, 2].map(n => spawn double(n))  // warning: write `[1, 2].parallel_map(n => double(n))`
    print(tasks.len())
    const _ = spawn send("Anna")        // warning: stopped at its first wait, `time.sleep(…)`
    print("done")                       // "sent to Anna" is never printed
}
```
