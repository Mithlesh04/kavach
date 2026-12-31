# 9.4 Channels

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

`Taken<T> = Item(value: T) | Closed` keeps a value and the channel's end apart, even when the values are optional: a `Channel<Order?>` can carry `none`, and `none` taken is `Item(value: none)`, not `Closed` ([decision 0097](../../decisions/0097-take-gives-taken.md)).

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

`for v in receive` takes values until `take()` gives `Closed`. Waiting in `put` and `take` is waiting in the sense of 9.7: other tasks run meanwhile, and tasks waiting on one channel go on in the order they started waiting. If every task waits and none can go on (a receiver whose sender never closes, say), the program panics: `every task is waiting for another one (a deadlock)`. A task waiting with a time limit (`within` or `.timeout`, 9.6), in `time.sleep` or for the network can go on, so it is never part of a deadlock.

`capacity` must be at least 1. As with a count in 4.9, one below 1 is a compile error when written as a number (or a `const` set to one), and a panic when worked out while running: `Channel<Int>(capacity: 0)` doesn't compile. Copies of an end share the channel, like `Shared` (6.2).

A receiver is gone once nothing holds it: every copy of the `Receiver` was let go, as when the task that held it ended. A task that sends to many, such as a chat room's, sees at once that a member left, since `try_put` gives `false`:

```kavach
members = members.filter(m => m.try_put(message))    // drops members that left, and those too slow to keep up
```

**One sender.** `Channel<T>(capacity: n, one_sender: true)` makes a channel that only one task puts into: a fast lane between two tasks on different cores, such as a game's simulation handing each frame to its renderer, or a feed handing messages to the task that answers them. It has the same methods, and they do what the table above says, but faster:

- Its `capacity` slots are made with the channel and never grow.
- While there are values to take and room to put, `put` and `take` take no lock: the sender and the takers meet only in the slots.
- A value only the sender holds goes to the taker as it is, with no copy, even across cores. A value the sender still holds elsewhere is copied, as on any channel (9.8).

```kavach
const (frames, next_frame) = Channel<Frame>(capacity: 3, one_sender: true)

spawn cores {
    for tick in 0..ticks {
        frames.put(simulate(tick))    // each frame made here goes over with no copy
    }
    frames.close()
}

for frame in next_frame {
    draw(frame)
}
```

The sender is the first task that puts, with `put` or `try_put`. A `put` or `try_put` from any other task panics: `` `put` from a second task into a channel made with `one_sender: true` ``, even when that task holds a copy of the `Sender`, and even after the first one ended. Any task may `close` it, and any number of tasks may take from it. `one_sender` is a `Bool`. All its places are made with the channel, so it has at most 134,217,728 of them (1 GB): a larger `capacity` panics. Both arguments are named, so they go in any order (3.2); `false`, or leaving it out, makes an ordinary channel (for a maintainer's review: a `Ring<T>` type was the other way to offer this).
