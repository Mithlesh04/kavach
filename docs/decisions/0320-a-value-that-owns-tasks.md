# 0320. A value that owns tasks

- **Status:** Accepted (a maintainer, 2026-12-23)
- **Date:** 2026-12-23

## Context

A task can't outlive the function that spawned it (spec 9.2). So a package function can't start work that goes on after it returns. Roop's `roop.open(...)` opens a window whose worker must run as long as the window, so every Roop program writes the worker's `spawn` itself, in `main`:

```kavach
const app = try roop.open(title: "Shop")
const _work = spawn app.work()
```

A maintainer chose the form on 2026-12-23: a built-in type `Tasks`, a value that owns tasks. A value keeps one, often in a record's field, and the tasks live as long as it does. This record settles the details.

## Decision

```kavach
type App {
    tasks: Tasks
    title: String
}

fn open(title: String) -> App {
    const app = App(tasks: Tasks(), title: title)
    app.tasks.spawn(work(title))   // lives as long as `app`
    app
}
```

- **`Tasks()`** makes an owner with no tasks. **`tasks.spawn(x)`** takes what `spawn` takes, worked out as 9.1 says, starts it as a task, and gives its `Task<T>`, as `spawn x` does. The task belongs to `tasks`, not to the function that called `spawn`: it is not cancelled when that function returns.
- **When the `Tasks` drops, its tasks are cancelled (9.6), then waited for,** in the order they were spawned, as a function's are when it returns. It drops as any value does: when its last holder's block ends (6.1). It is not freed at its last use. Copies are the same owner, as copies of a `Shared` are one value (6.2); there is no new rule for copying.
- **A `Tasks` stays in the task that made it.** A value that is or holds one can't go into another task. It can't be used inside a spawned expression or a lambda given to `parallel_map` or `time.after` when it comes from outside, or be given to one. A task can't give one back (`Task<T>`), and a channel, a `Shared` and a module constant can't hold one. Each is a compile error. A task holding its own owner would keep it alive forever, and a task on another thread works on copies (9.5), which would be second owners of the same tasks.
- **A task that fails keeps its error in its `Task`**, where `.wait()` reads it, as now. It doesn't cancel the owner's other tasks: 9.2's sibling cancellation comes from a function passing an error on and returning, and these tasks are not that function's. An error nobody read is printed when the `Tasks` drops (9.1). There is no `wait_all`: a program that needs the results keeps the handles.
- **A long-lived owner doesn't grow without end:** a task that has ended is let go of, as a function lets go of its ended tasks while it runs (9.2). A handle the program kept still gives the result.
- **What may be left unused:** the `Task` that `tasks.spawn(x)` gives, as with a `spawn` on a line of its own (14.2). 9.2's two warnings about lost work don't apply: these tasks are not cancelled when the function returns.
- **`.spawn` is only for `Tasks`.** `spawn` stays a keyword; after a dot it means this method. `spawn thread`, `cores`, `process` and `within` aren't offered here; a task the owner starts can use them inside.

## Consequences

- `roop.open` can keep its worker in the `App` it gives, and Roop programs lose the `spawn` line. The worker is given what it works on, not the value that holds the `Tasks`: `app.tasks.spawn(work(app))` is refused, as `app` would go into the task.
- The promise of 9.2 holds in a wider form: a task never outlives what owns it, a function or a `Tasks`.
- The interpreter and native code both gain an owner object; native code keeps a `Tasks` alive to the end of its block, as it does a socket.
- A `Tasks` and a value with `Drop` that end in the same block: when the `Drop` value ends after the `Tasks`, native code may end the `Tasks` first. Kept as a note in 9.2's open questions. Settled 2026-12-24: it ends in its place among the block's values, the last made first (6.1), in both engines.

## Alternatives considered

- **`spawn` that hands a task to the caller** (`spawn detached`, or a `Task` returned out of the function stays alive): every function could leak a task by returning it, and 9.2's warnings would lose their meaning.
- **A task group with a block** (`tasks { … }`, as Swift's `withTaskGroup` or Trio's nursery): the group ends with its block, so it can't outlive `open` either.
- **A `Tasks` that can't be copied (moves only):** Kavach has no values that move only; a new kind of value for one type costs more than it gives. Copies sharing one owner, as `Shared` does, keep the rule small.
- **`wait_all()` on a `Tasks`:** not needed yet. The handles give the results and errors.
