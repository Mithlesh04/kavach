# 9.1 Tasks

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

A task that gives nothing is a `Task<()>` (a maintainer, 2026-12-30), so a record, a list or a parameter can keep one. `.wait()` then only waits, and still says when the task failed.

```kavach
type Panel {
    tasks: Tasks                  // 9.2
    saving: Task<()>?
}

const saving: Task<()> = spawn save("a.txt")
saving.wait() catch e => print(`not saved: {e}`)
```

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

**`return`, `try` and `fail` in a spawned block belong to the task,** not to the function around it. `return` ends the task and gives its value; `try` and `fail` end it with an error, which comes out of `.wait()`, so the function needs no `!` for them. The block's `return`s and its last value are of one type, as a lambda's are (3.3); when they aren't, the error is on the line of the block's `{`. `break` and `continue` can't leave the block for a loop around it (for a maintainer's review):

```kavach
fn count(path: String) -> String uses Fs.read {
    const t = spawn {
        const text = try fs.read_text(path)    // a missing file fails the task
        if text.is_empty() {
            return 0                           // the task's value, not `count`'s
        }
        text.lines().len()
    }
    const n = t.wait() catch _ => return "no file"
    `{n} lines`
}
```

**A `Drop` value a task gave** is one value with each copy `.wait()` gave, so its `drop` runs once. Like any value, it drops when the last holder's block ends ([6.1](../06-memory.md#61-level-1-automatic)): the block that holds the `Task` and the copies, even an inner one, such as an `if` or a loop's round. A copy moved out of that block, returned or kept in a variable outside it, keeps the value alive there. A task still running when its `Task` is let go of hands its value over later; that value drops when the function that spawned the task lets go of it (9.2).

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

**An error nobody reads is not lost** ([decision 0075](../../decisions/0075-cancelling-tasks.md)). An error in a task never stops the program. But when a task that failed is let go of and no `.wait()` read its error, the error is printed to standard error, with where the task was spawned. That happens when the function that spawned it returns (9.2), or, for a `Task` handed out of that function, when the last holder lets it go. The program goes on, and its exit code doesn't change:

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

Each such task prints its own error, one line for each, in the order the function spawned them.

A `spawn` on a line of its own starts a task nobody waits for, as `go f()` does in Go: `spawn serve(app)` is the same as `const _t = spawn serve(app)`. The task is still cancelled when the function that spawned it returns (9.2), and an error in it is still printed. A `Task` kept in a name that is never used gets a warning (1.4); a name starting with `_`, as above, says nobody waits for it on purpose and silences the warning. A task that is surely stopped before its work is done gets another, under any name (9.2).

A panic (5.6) stops only the task it happens in. It is printed when it happens, `panic: <message>` and its place, and `.wait()` on that task fails with an error whose message is `panicked: <message> at <file>:<line>` ([decision 0065](../../decisions/0065-a-panic-stops-only-its-task.md)). When that error ends `main`, the program's last line doesn't print it again: it says `error: the panic above ended the program`. A panicked task nobody waits for prints its panic only once too: it isn't printed again as an error nobody read (above). A panic in the main task ends the program (5.8). A panic inside the function of a `Shared` value's `update` (6.2) leaves the value as it was, and other tasks can go on using it.

```kavach
fn item(xs: [Int], at: Int) -> Int {
    const task = spawn xs[at]       // not a call: it all runs in the task
    task.wait() catch e => {
        print(`{e}`)                // panicked: index 5 is out of range: the list has 2 items at main.kav:2
        0
    }
}

const n = item([1, 2], 5)           // 0
```
