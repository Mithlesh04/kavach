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

## A value that owns tasks

**`Tasks`** ([decision 0320](../../decisions/0320-a-value-that-owns-tasks.md)) is the long-lived owner for work that must go on after a function returns, such as a window's worker. `Tasks()` makes one with no tasks. `tasks.spawn(x)` takes what `spawn` takes, worked out as 9.1 says, starts it as a task and gives its `Task<T>`. The task belongs to `tasks`, not to the function that called `.spawn`, so it is not cancelled when that function returns. A record's field is the usual place for a `Tasks`:

```kavach
use std.time

type App {
    tasks: Tasks
    title: String
}

fn tick(title: String) {
    for i in 1..=2 {
        time.sleep(10.ms)
        print(`{title} {i}`)
    }
}

fn open(title: String) -> App {
    const app = App(tasks: Tasks(), title: title)
    app.tasks.spawn(tick(title))     // lives as long as `app`
    app
}

fn main() {
    const _app = open("clock")
    time.sleep(50.ms)
    print("closing")
}                                    // `_app` drops: its tasks are cancelled, then waited for
// clock 1
// clock 2
// closing
```

- **When a `Tasks` drops, its tasks still running are cancelled (9.6) and then waited for**, in the order they were spawned, as a function's are when it returns. A `Tasks` drops when its last holder's block ends (6.1), not at its last use, in its place among the block's values, the last made first: a `Drop` value made after it runs `drop` before its tasks end, and one made before it, after. Copies are one owner, as copies of a `Shared` are one value (6.2).
- **A task that fails** keeps its error in its `Task`, where `.wait()` reads it. It doesn't cancel the owner's other tasks: the sibling cancellation above comes from a function passing an error on, and these tasks are not the function's. An error nobody read is printed when the `Tasks` drops (9.1).
- A task that has ended is let go of while the `Tasks` lives, so an owner that starts a task for each request doesn't grow without end. A handle the program kept still gives the result.
- The `Task` that `.spawn` gives may be left unused (14.2), and the two warnings above don't apply to it.
- **A task keeps the narrowed rights of the function that spawned it**, the folders of `uses Fs("…")` and the addresses of `uses Net(…)` (8.1), for its whole life. When that function returns, its task in a `Tasks` keeps them: it gets no wider rights from the code that holds the `Tasks`.

```kavach
fn open(go: Receiver<Int>) -> Store uses Fs("./notes") {
    const tasks = Tasks()
    const done = tasks.spawn(check(go))   // `check` runs after `open` returns
    Store(tasks: tasks, done: done)
}

fn check(go: Receiver<Int>) -> String {
    const _ = go.take()
    fs.read_text("./secret.txt") catch e => `{e}`   // Denied: still kept to ./notes
}
```
- **A `Tasks` stays in the task that made it.** A value that is or holds one can't go into another task, so a task can never keep its own owner alive. These are compile errors: using such a value inside a spawned expression, a call given a time limit (`x.timeout(d)`, 9.6), or a lambda given to `parallel_map` or `time.after`, when it comes from outside it, or giving one to them; a task that gives one (`Task<T>`), and a call given a time limit that gives one; an agent's event (8.8) that takes or gives one; and a channel, a `Shared` or a module constant (1.13) that holds one. Give the task what it works on instead:

```kavach
type Panel {
    title: String
}
type App {
    tasks: Tasks
    panel: Panel
}

fn work(p: Panel) {
    print(p.title)
}

fn show(app: App) {
    print(app.panel.title)
}

fn start(app: App) {
    app.tasks.spawn(work(app.panel))    // fine: `app.panel` holds no `Tasks`
    app.tasks.spawn(show(app))          // error: `app` holds a `Tasks`, which can't go into a task
}
```

`.spawn` is only a method of `Tasks`; `spawn` stays a keyword. `spawn thread`, `cores`, `process` and `within` aren't offered on it; a task it starts can use them.
