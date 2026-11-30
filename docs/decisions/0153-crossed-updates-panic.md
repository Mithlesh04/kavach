# 0153. Crossed `update`s panic instead of waiting forever

- **Status:** Accepted (a maintainer's choice, 2026-11-30)
- **Date:** 2026-11-30
- **Amends:** [0052](0052-shared-update-holds-its-lock-and-never-waits.md), whose "a `Shared` value can't deadlock through `update`" no longer holds once an `update` may update another `Shared` inside it
- **Changes:** spec [6.2](../spec/06-memory.md#62-level-2-shared-state); `runtime/native` (`send/crossed.rs`)

## Context

Since to-do item 19, an `update` of one `Shared` may update another `Shared` inside it (spec 6.2). Two tasks started with `spawn cores` (spec 9.8), which run at the same time, can then wait for each other:

```kavach
fn cross(first: Shared<Int>, second: Shared<Int>) {
    first.update(n => {
        second.update(m => m + 1)
        n + 1
    })
}

const a = Shared(0)
const b = Shared(0)
const one = spawn cores cross(a, b)
const two = spawn cores cross(b, a)
```

When the two overlap, task one holds `a`'s lock and waits for `b`'s while task two holds `b`'s and waits for `a`'s. Native code spun for ever.

No fix keeps "it just waits". Each task has already read its own value. Whichever finished second would store a value worked out from a read the other's change made stale, so an update would be lost, unless its function ran again from the start. Running it again is the compare-and-swap option that 0052 turned down, as the function may have effects. Taking the locks in a fixed order (by address) with a try-lock and backing off has the same problem: to back off, a task must let go of a lock its function has already read under. So one of the two must stop.

## Decision

**When an `update` would wait for a lock in a circle of waits, the task whose wait would close the circle panics. The other task goes on.**

- A task that holds a `Shared`'s lock and finds another one taken notes what it waits for. It then follows the chain: the lock's holder, what that task waits for, and so on. If the chain comes back to a lock this task holds, the task panics with "these `update`s wait for each other". Noting the wait and following the chain happen under one lock, so of two tasks that close a circle, the second always sees the first's wait.
- The panic stops only its task ([decision 0065](0065-a-panic-stops-only-its-task.md)). Its `update`s store nothing and let go of their locks, so the other task takes the lock it waited for and ends its `update`s.
- Only a task that already holds a lock can be part of a circle, so a wait with nothing held is never noted. A wait that finds the lock free costs nothing more than before.
- The panic depends on timing. Without the overlap (tasks not started with `spawn cores`, which take turns, one core, or the two `update`s at different times), both tasks end and nothing panics. The interpreter runs one task at a time and never hands off inside an `update`, so the same program ends there without a panic.

## Consequences

- A program that would have hung panics instead, with a message that says what happened. Nothing else changes.
- Which task panics, and whether one does, depends on timing. A test on one core will not show the panic. The rule for programs stays: do not update two `Shared` values inside each other in both orders.
- The cost is only on the slow path: one global lock taken when a task that holds a lock must wait for another.

## Alternatives considered

- **Fix the order per run (like Linux's lockdep).** The first time `b` is updated inside `a`'s `update`, a-before-b is recorded, and a later `a` inside `b` panics, even with no other task running. It catches the bug on one core and in tests too. But a one-task program that nests both ways panics although it could never hang, and it needs a table of pairs.
- **A fixed language rule.** Inside an `update`, only a `Shared` made later than the one being updated may be updated (each `Shared` gets a number when it is made). The same panic every run, on any core, for one comparison. But it is an odd rule to explain, and the order of values made by tasks running at once depends on timing.
- **Undo item 19's freedom.** Any `update` inside an `update` panics. Simplest, but it takes back what 6.2 just allowed.
- **Run the function again** (compare and swap) or **take locks in address order and back off**: both need a function that can run again, which 0052 turned down.
