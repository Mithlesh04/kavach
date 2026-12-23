# 0321. Controls for running agents

- **Status:** Accepted (a maintainer, 2026-12-23)
- **Date:** 2026-12-23

## Context

A durable agent keeps its unfinished events in a journal and goes on with them at the next start (spec 8.5). An event that never finishes is set aside after 3 starts. Today a person can't pause an agent, stop it, end one event for good, or decide what happens to an event that was set aside, except by editing files in the agent's folder. A program can't look at its agent's unfinished events before `start` reruns them.

A maintainer chose the controls on 2026-12-23 ([to-do, 1.1](../vision/todo.md)): pause and resume, stop and cancel, list, and retry or drop an event set aside. Each works from code and from the command line, is written to the audit log, and holds after a restart. In code, the controls are reached through the agent's own type, not its name in a string, and also work before the agent starts. Lifecycle events let an agent act when these things happen; a maintainer chose their form on 2026-12-23.

## Decision

### An event's id

Each event has an id: the agent's name and the event's number, `RefundBot-17`. It is the start of its requests' ids (`RefundBot-17-2`, spec 8.3) and the number in the audit log (`request#17`, 8.6). In code an event is an `AgentEvent` (14.16):

```kavach
type AgentEvent {
    id: String              // "RefundBot-17"
    handler: String         // "request"
    state: EventState       // Unfinished | WaitingForPerson(requests: [String]) | SetAside(why: String)
    starts: Int             // how many times it started without finishing
}
```

Its arguments aren't in it: the journal holds secret ones as they are.

### Before `start`: the agent's type

```kavach
fn main() ! Error uses Agents {
    for e in try RefundBot.unfinished() {          // unfinished and set aside, oldest first
        if e.handler == "request" and e.starts > 1 {
            try RefundBot.cancel(e.id, by: "night-job", reason: "a person will look at it")
        }
    }
    try RefundBot.retry("RefundBot-9", by: "anna")           // a set-aside event goes back into the journal
    try RefundBot.drop("RefundBot-4", by: "anna")            // a set-aside event is deleted
    const s = try RefundBot.status()
    print(`{s.unfinished.len()} left, paused: {s.paused}`)
    const bot = RefundBot.start()                  // reruns only what is left
    bot.wait()
}
```

- `unfinished()`, `status()`, `cancel`, `retry` and `drop` read and change the files of the agent's folder (8.5), so they work before `start` and while a program runs the agent, this one or another; a running program sees a cancel at the event's next call.
- They fail with `AgentError`: `NotFound(id)` and `Failed(message)`. An agent that keeps nothing has no events: `unfinished()` is empty.
- An agent with no journal has no unfinished events: `unfinished()` is empty.

### On the running agent

```kavach
const bot = RefundBot.start()
bot.pause()       // nothing reaches the world: each capability call and `ask` waits
bot.resume()
bot.stop()        // this handle's events stop at their next call and stay unfinished
```

- **Pause.** While the agent is paused, each capability call and `ask` of its handlers waits before it is made, checked each second, as a call waits for a person (8.3). So nothing reaches the world, whether the event was running or sent after the pause. A request's deadline keeps running. An event that waits this way lets `start` return, as one that waits for a person does.
- **Stop.** Each later call of an event sent through this handle is refused with `Denied("RefundBot was stopped")`, and the event stays unfinished in the journal: it goes on at the next start. A send on the handle after the stop fails with the same reason. A new `start` makes a new handle.
- **Cancel** (by id) ends one event for good. A request it waits on is withdrawn, and each of its calls from then on is refused with `Denied("cancelled by anna: duplicate")`; the event ends when its handler returns. One that isn't running ends at the next start without running.
- **Retry** takes an event out of the set-aside file. It goes back into the journal at the next start, with its count of starts at 0.
- **Drop** deletes a set-aside event. Only set-aside events can be retried or dropped; an unfinished one is cancelled.
- `retry` and `drop` take `by:` too, for the audit log: `RefundBot.retry("RefundBot-9", by: "anna")`.

### The command line

```
kavach agents list                                   # each agent: paused or not, its unfinished, waiting and set-aside events
kavach agents pause RefundBot --as anna [--reason "audit"]
kavach agents resume RefundBot --as anna
kavach agents cancel RefundBot-17 --as anna [--reason "duplicate"]
kavach agents retry RefundBot-9 --as anna
kavach agents drop RefundBot-4 --as anna
```

The command acts on the agent's folder, whether a program runs the agent or not: a running program sees a pause or a cancel at the agent's next call. `--as` is required, as for `kavach approve` (10.5).

### The audit log and restarts

- Every control is written to the agent's audit log, with who gave it and why: `control: paused by anna (audit)`, `control: event #17 of request cancelled by anna (duplicate)`, `control: event #9 of request retried by anna`. The order is kept in the agent's folder, and the program that runs the agent writes the line, at the agent's next call or start, so the log stays one chain (8.6).
- **Pause is kept in the agent's folder.** A paused agent starts paused: its unfinished events go on up to their first call, and wait there. Stop is not kept: it ends a handle, not the agent.
- Cancel, retry and drop are kept in the folder too, so they hold across restarts.

### Who may control an agent

- In code, the controls on the agent's type need the built-in capability `Agents`, which an agent's `can` may never list, as with `Approvals` (8.3, 14.16). So an agent can't cancel its own events or lift its own pause, and a library can't do it without its caller granting it.
- The methods on a running agent (`pause`, `resume`, `stop`, `wait`) need nothing: the code that holds the handle started the agent.
- On the command line, whoever can write the agent's folder, as for approvals.

### Lifecycle events

Kavach's own events have names that start with `agent.`. A program's own event names can't hold a dot, so none is taken from it: an agent may have its own `on paused` too.

```kavach
agent RefundBot {
    can Payments.refund, Email.send

    on agent.restarted(unfinished: [AgentEvent]) ! Error {     // at start, before they go on
        try Email.send("ops@example.com", `{unfinished.len()} refunds go on`)
    }
    on agent.set_aside(event: AgentEvent) ! Error {
        try Email.send("ops@example.com", `set aside: {event.id}`)
    }
    on agent.paused(by: String, reason: String) {}
    on agent.resumed(by: String) {}
    on agent.stopped(by: String) {}

    on request(order: Order) ! Error { … }
}
```

- Each is optional, and takes exactly the parameters shown (a compile error otherwise); another name after `agent.` is a compile error.
- `agent.restarted` runs when `start` finds unfinished events, before they go on; `agent.set_aside` once for each event `start` sets aside. `agent.paused`, `agent.resumed` and `agent.stopped` run when the running agent's `pause()`, `resume()` or `stop()` is called, with `by` the text `the program`. A control from the command line is in the audit log; it runs no lifecycle event.
- A lifecycle event is an event like any other: its calls go through `can`, limits, approvals and the audit log, and it is journaled. One that fails is written to the audit log; it doesn't stop the agent. Code can't send one: `bot.agent` is no field.

## Consequences

- An operator can pause an agent, end a stuck event, and deal with events set aside without touching files; each step is in the audit log.
- A program can decide about unfinished events before they rerun, instead of after.
- New names: `Agents` (a capability), `AgentEvent`, `EventState`, `AgentStatus` and `AgentError` in std.agents (14.16), and `kavach agents` (10.5). Spec 8.3, 8.5, 8.6, 10.5 and 14.16 change.
- Both ways of running need a control file in the agent's folder, read when a program starts and while it runs.

## Alternatives considered

- **Controls by the agent's name in a string, `agents.pause("RefundBot")`.** A typo is found only at run time; a maintainer chose the agent's type.
- **Pause refuses new events with `Denied` instead of making them wait.** Simpler, but every sender must then retry; waiting keeps sends correct, and `.timeout(d)` gives a sender a limit.
- **Stop kept across restarts.** Then a stopped agent would need a second command to start again; pause already does that job.
- **Cancel for a set-aside event too.** Drop does that; one word for each state keeps the list short.
- **Lifecycle events as functions given to `start`.** Plain program code, but not guarded or audited, and repeated at each `start`.
- **A stream of changes on the agent's type** (`RefundBot.changes()`). Fits a server's loop, but needs a task to read it, and changes before the reader starts are lost.
- **Lifecycle events with plain names** (`on restarted`). They would take names from the program's own events.
