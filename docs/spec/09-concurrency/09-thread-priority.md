# 9.9 A thread's priority

Some work must not wait behind other work: a game's sound must be ready before the sound device runs dry, and its frame before the screen shows the next one. `tasks.set_priority(p)` of `std.tasks` asks the system to run the calling thread ahead of others (`High`), behind them (`Low`), or as usual (`Normal`):

```kavach
use std.tasks

fn main() {
    const sound = spawn thread {
        tasks.set_priority(Priority.High)
        mix_until_the_end()
    }
    play_the_game()
    sound.wait() catch e => print(`sound stopped: {e}`)
}
```

`Priority = Low | Normal | High`. A thread starts at `Normal`. Any other name, as `Priority.Top`, is `unknown-name`, as for every union (2.6).

- It sets the priority of a **thread**, so it is called where the code has one of its own: in a `spawn thread` block, or in `main`. Called anywhere else, it is a compile error: in a function, as it could be called from any task; in a plain `spawn` or a `spawn cores` block, or in a function value, as these run on a thread other tasks share. Plain `spawn` tasks of `main` run on `main`'s thread (9.8), so they run at its priority too.
- It is a request. Where the system refuses it, the thread keeps the priority it had, and the program goes on: no error, no panic. Linux lets a program raise a thread's priority only with the right permission (`CAP_SYS_NICE`, or a raised `RLIMIT_NICE`), and the same goes for going back to `Normal` after `Low`.
- On Windows, the three are the system's lowest, normal and highest thread priorities (`THREAD_PRIORITY_LOWEST`, `_NORMAL`, `_HIGHEST`). On Linux they are the thread's nice values 10, 0 and -10. Elsewhere it does nothing yet.
- It changes only how fast the program runs, never what it prints (9.7).
- It needs no capability: it changes only how the program's own threads share the machine.

For a maintainer's review (2026-12-09): a function for the calling thread, with no new syntax, was chosen over `spawn thread(priority: High) f()`, which pinning a task to a core (to-do, Rath's ask 10) could later share; that it is best-effort and gives back nothing; that it needs no capability; and the nice values on Linux.
