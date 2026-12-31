# 9.7 Taking turns

Tasks take turns in an order the language defines, so a program prints the same every time it runs, whether it is interpreted or built:

- `spawn` makes the new task ready. The task that spawned it keeps running.
- A task runs until it **waits**: for another task (`.wait()`, or a function that spawned tasks returning, 9.2), for time (`time.sleep_ms`, a round of `time.every_ms`), for a channel (9.4), a socket, a file (below), or a screen's next frame (`screen.frame()`, 14.24). Then the task that became ready first runs. Tasks that became ready at the same time run in the order they were made ready: two sleeps that end together, in the order they began.
- A waiting task becomes ready when what it waits for happens. When no task is ready, the program waits for the earliest of them.
- A sleep counts from when its task became ready, not from when the machine got round to running it: a sleeping task becomes ready at its time, and a task that waited for its turn has that wait taken off its next sleep. What a task runs before it sleeps doesn't count for the order either, up to 1 ms: of two tasks that do the same work and sleep as long, the one that was ready first wakes first, though the machine was slower with it. For that a sleep may end up to 1 ms late, never early. So a busy machine doesn't change the order.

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

Turns fix the order of what tasks do that others can see, not when they compute. For a task spawned with `spawn thread` (9.8), native code may let a new task compute ahead, on another core, until its first such effect (printing, files, channels, a `Shared` value's `get`, `set` or `update`, spawning, waiting, a panic, ending), which then waits for its turn ([decision 0020](../../decisions/0020-tasks-take-turns.md)). An LLVM build always does (decision 0018); Cranelift's code does in a program with `spawn cores` (for a maintainer's review). Values are copied into a task (9.5), so this changes no program's results, only how fast it runs.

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

`std.app`'s dialogs (14.30) wait the same way, for the person.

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
