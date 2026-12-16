# 9.10 Waiting on several channels

`select` waits on several channels at once and runs the arm of the first wait that can go on, as Go's `select` does ([decision 0226](../../decisions/0226-select-over-channels.md)):

```kavach
fn serve(orders: Receiver<Order>, quit: Receiver<Bool>) {
    while true {
        select {
            Taken.Item(order) = orders.take() => handle(order),
            quit.take() => break,
            after 5.seconds => print("no orders for 5 s"),
        }
    }
}
```

An arm is a wait, then `=>` and what to run:

| Arm | Runs when |
|---|---|
| `p = receive.take() => …` | `take()` can give something now: a value, or `Taken.Closed` (9.4). The pattern `p` takes the `Taken<T>` apart |
| `receive.take() => …` | The same, and what was taken is not kept |
| `send.put(v) => …` | `v` went into the channel |
| `after d => …` | `d`, a `Duration`, passed since the `select` started, and no other arm could go on, wherever the `after` is written |
| `else => …` | Every other arm is left out (below): their channels are all closed and empty |

Arms end at a comma or at a line end, as a `match`'s do (4.3).

**What it works out first.** When the `select` starts, it works out each arm's channel and each `put`'s value, in the order written, then `after`'s duration. Each is worked out once, whichever arm runs.

**Which arm runs.** The `select` tries its arms in the order written, and the first that can go on runs. Only that one takes or puts: the others take nothing, and a `put`'s value that didn't go in is let go. When none can go on, the task waits (9.7) until one can, then tries them again in order. When several can go on at once, the one written first runs, on every run, as turns do (9.7); Go picks one at random instead. So an arm whose channel always has a value keeps the arms after it from running: write first the arm that should win.

```kavach
fn main() {
    const (send_urgent, urgent) = Channel<String>(capacity: 4)
    const (send_normal, normal) = Channel<String>(capacity: 4)
    send_normal.put("tidy up")
    send_urgent.put("fire")
    select {
        Taken.Item(job) = urgent.take() => print(job),
        Taken.Item(job) = normal.take() => print(job),
    }
}
// fire
```

**A closed channel.** What an arm does once its channel is closed and empty depends on how it is written:

| Arm | When its channel is closed and empty |
|---|---|
| `Taken.Item(x) = r.take()` | Left out: no value can come any more |
| `t = r.take()`, or `r.take()` alone | Runs, as `take()` gives `Taken.Closed` at once |
| `s.put(v)` | Panics, as `put` does (9.4), also when every receiver is gone. A `put` arm is never left out |

When every arm is left out, `else` runs. Without an `else`, the `select` panics: `every channel of this select is closed`. An `after` doesn't change that: no arm can run any more, so waiting for the time would only hide it (for a maintainer's review).

With `else`, a loop can take from two channels until both are closed:

```kavach
fn merge(a: Receiver<Int>, b: Receiver<Int>) {
    let more = true
    while more {
        select {
            Taken.Item(n) = a.take() => print(`a {n}`),
            Taken.Item(n) = b.take() => print(`b {n}`),
            else => more = false,       // both are closed and empty
        }
    }
}
```

A `select` that is already waiting does the same when a channel closes while it waits.

**A time limit.** `after d` runs when `d` has passed since the `select` started and no other arm could go on first. `d` is any expression that gives a `Duration`: `after limit`, `after (end - now)`. `after 0.ms`, or a duration below 0, tries each arm once and never waits: a `put` that sends only when there is room, as `try_put` does, but for one of several channels.

```kavach
select {
    send_fast.put(frame) => {},
    send_slow.put(frame) => {},
    after 0.ms => print("both full: frame dropped"),
}
```

**Rules the compiler checks** (each mistake has the code `select`, 13.6):

- A wait is written as the call itself: `receive.take()` or `send.put(v)`. Any other expression, such as `try_take()`, `take().timeout(d)` or a task's `.wait()`, is a compile error.
- The pattern of a `take` arm is one every `Taken<T>` matches (a name, `_`), or `Taken.Item(p)` where every value matches `p` (1.12). A `put` arm has no pattern.
- A `select` has at least one wait, at most one `after` and at most one `else`. An `else` needs an arm with a `Taken.Item(…)` pattern, as it could never run otherwise.

Like `match`, a `select` is an expression: it gives the value of the arm that ran, and its arms give the same type. A `break` or `continue` in an arm acts on the loop around the `select`.

A `select` is a wait, like the waits it is made of: it can't be inside the function given to `Shared.update` (6.2), and a cancel or a time limit (9.6) stops it while it waits, with nothing taken or put. A task waiting in a `select` counts, on each of its channels, as one more task waiting there, in the order it started waiting (9.4). A `put` arm on a channel made with `one_sender: true` is a `put` from this task (9.4).

Accepted by a maintainer (2026-12-10, [decision 0226](../../decisions/0226-select-over-channels.md)): `select` and `after` are words only there (1.6), so no program's names change; arms tried in the order written rather than at random, so every run prints the same; an arm with a `Taken.Item(…)` pattern left out once its channel is closed, with `else` running when all are, as Tokio's `select!` does; and `after 0.ms`, not a separate arm, for a `select` that never waits.
