# 0312. The calls of an agent's event have numbers

- **Status:** Accepted (a maintainer, 2026-12-17)
- **Date:** 2026-12-17
- **Changes:** [0025](0025-agents-resume-by-replaying-a-journal.md), [0062](0062-crashes-restarts-and-clocks.md), [0072](0072-approvals-that-wait-across-restarts.md), spec [8.5](../spec/08-capabilities-and-agents/05-agent-modes.md), [14.16](../spec/14-standard-library/16-agents.md)

## Context

A durable handler runs again after a crash, and the journal gives each call its outcome back. Until 1.0.0 the journal was read in order: the first outcome belongs to the first call. That holds while the handler runs alone. Two calls in tasks can end in another order than they began, so one could get the other's outcome: two refunds could swap their receipts without a word. 1.0.0 was made safe by giving up: an event whose tasks made calls is set aside after a crash. Calls at the same time also shared one `agents.call_key()`, so a service that drops repeats could drop a real call.

## Decision

1. **Until its first task, a handler's calls are numbered 1, 2, 3** and read in order, as before. Nothing else runs, so the order is certain. Their journal lines don't change.
2. **From the first task on, a call's number is its content:** a hash of the method and its arguments, and a count among equal calls of the event (`k3m9q2wa7t5cb`, then `k3m9q2wa7t5cbx2`). The journal line has the number, and a call is given the outcome with its number. A line before it says that the call began. The number is also the last part of the call's key, and the key is the number of its approval request.
3. **A call inside another call's implementation** gets a number too, made with the outer call's. It isn't journaled: the outer call's outcome is.
4. **The code must ask for what it asked for before.** When the journal doesn't know a call, but has another request of that task at that place that nobody asked for yet, the event stops with a panic, and the call isn't made. A call that began before the stop is known, so it may run again although another task makes it now. The event isn't done although a task's error is caught. Outcomes that no call asked for by the event's end are reported on standard error and in the audit log.
5. **Clock reads, waits and time limits are read back by place:** which task, and which step of it.
6. **The hash is keyed** with 128 random bits for each event (the *salt*), written in the event's line with a check. A number is shown in approval requests, and an argument can be a secret that is easy to guess, such as a PIN.

## Why it is right

1. A call gets a recorded outcome only under its own number, so only when it is the same request, whatever order the tasks run in.
2. Equal requests are counted and each outcome is used once. So each request is made exactly as often as the code asks for it.
3. A call the crash cut off has the same number in the next run, as method, arguments and count don't depend on the order. So it has the same key, and no other call has that key.
4. When the code asks for something else than before, nothing is guessed: the event stops.
5. A limit or a clock reading is no request. The code alone decides a task's place, so it is the same in the next run.

`runtime/core/src/journal/tests/stops.rs` checks 1 to 3 with random events, random orders and random stops, against a service that drops repeated keys.

**Two equal requests, one recorded, one cut off.** Both ask for a refund of 60. The first to start is count 1, the second count 2, and only count 2 was recorded. After the restart the first to ask is count 1 again. The journal has no outcome for it, so it runs, with the key of count 1. The second to ask is count 2 and gets the recorded outcome. Which task asks first can differ from the first run. That changes nothing for the service: it sees key 1 again for the call that was cut off, and never key 2, so it can't take one key for two payments, or two keys for one. The tasks may get each other's receipt, as in a run in which the other one started first. Both asked for the same thing.

**A lost or changed salt.** No number could be found again, so each call would look new and be made twice. The check in the salt finds a lost or damaged one when the agent starts. An event with numbered calls and no whole salt is set aside and not run, and Kavach says why.

## Consequences

- An event whose tasks made calls goes on after a restart.
- A task that puts a random value into an argument makes the event stop after a crash. The message says to make the value before the first task, where the order is certain and the call gets its outcome by its place, or in the code that sends the event. A clock reading is journaled (point 5), so it is the same in the second run.
- Workers that take work from a channel are safe, as only the content counts. With time limits in them, a limit's result can be read at another piece of work. Sometimes the event stops without need: a worker makes a new call at a place whose old request another worker is still to ask for. It can happen when a worker waits between taking a piece and its call, or when pieces ask for the same as other tasks do. Nothing is doubled, and the next start tries again. The random test allows this stop only for events with such workers.
- Journals of 1.0.0 are read: lines without a number in order, and an event with a call marked `"task": true` and no number is set aside. New lines have that mark too, so a program built with 1.0.0 sets such an event aside and doesn't misread it.
- A key is longer once a handler has started a task.
- A call made after the first task writes a second line, when it begins. It isn't forced to the disk: if a power cut loses it, such a call can only stop the event, not double a call.
- Two calls that differ only in an argument with no JSON meaning (a function, a channel, a `Shared`) count as equal.

## Alternatives considered

- **Number the calls in the order they start.** After a restart, recorded calls answer at once, so a task's second call starts before another task's first. The numbers would move.
- **Number them by task and place only.** It is certain for tasks whose work the code decides, but not for workers that share a channel: worker 1 would get the outcome of other work.
- **Journal every choice the scheduler makes,** so that a run can be repeated exactly. It costs a write to the disk for each wait, and ties a journal to one build of the scheduler.
- **Run a durable handler's calls one after another.** No question of order, and no reason to use tasks.
