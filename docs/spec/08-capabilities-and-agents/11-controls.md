# 8.11 Controlling a running agent

A person or a program can pause an agent, stop it, end one of its events for good, and decide what happens to an event that was set aside (8.5). Each control works from code and from the command line, is written to the audit log (8.6), and holds after a restart ([decision 0321](../../decisions/0321-controls-for-running-agents.md)).

## An event's id

Each event of a durable agent (8.5) has an id: the agent's name and the event's number, `RefundBot-17`. Its requests' ids start with it (`RefundBot-17-2`, 8.3), and the audit log shows the number (`request#17`, 8.6). In code an event is an `AgentEvent` (14.16):

```kavach
pub type AgentEvent {
    pub id: String              // "RefundBot-17"
    pub handler: String         // "request"
    pub state: EventState
    pub starts: Int             // how many times it started without finishing
}

pub type EventState = Unfinished | WaitingForPerson(requests: [String]) | SetAside(why: String)
```

An event's arguments aren't in it: the journal holds them as they are, secret ones too (8.5), so they stay there.

## Before `start`, and while it runs: the agent's type

```kavach
use std.agents

fn main() ! Error uses Agents {
    for e in try RefundBot.unfinished() {          // unfinished, waiting and set aside, oldest first
        if e.starts > 1 {
            try RefundBot.cancel(e.id, by: "night-job", reason: "a person will look at it")
        }
    }
    try RefundBot.retry("RefundBot-9", by: "anna")  // a set-aside event goes back into the journal
    try RefundBot.drop("RefundBot-4", by: "anna")   // a set-aside event is deleted
    const s = try RefundBot.status()
    print(`{s.unfinished.len()} left, paused: {s.paused}`)
    const bot = RefundBot.start()                  // goes on with what is left
    bot.wait()
}
```

| Method | Does |
|---|---|
| `RefundBot.unfinished() -> [AgentEvent] ! AgentError` | The agent's events that haven't ended, those waiting for a person and those set aside, oldest first. A cancelled one is left out. |
| `RefundBot.status() -> AgentStatus ! AgentError` | `paused: Bool`, `paused_by: String` (empty when not paused), `unfinished: [AgentEvent]`, `waiting: [String]` (the requests waiting for a person) and `set_aside: [AgentEvent]`. |
| `RefundBot.cancel(id, by: String, reason: String = "") ! AgentError` | Ends event `id` for good (below). |
| `RefundBot.retry(id, by: String) ! AgentError` | Puts set-aside event `id` back into the journal at the next start, with its count of starts at 0. |
| `RefundBot.drop(id, by: String) ! AgentError` | Deletes set-aside event `id`. |

- They read and change the agent's folder (8.5), so they work before `start` and while a program runs the agent, this one or another.
- They fail with `AgentError`: `NotFound(id)` when no such event is in that state, and `Failed(message)` when the folder can't be read or written.
- An agent with no folder, and any agent under `kavach test` or in a dry run, keeps nothing (8.5): `unfinished()` is empty, and `cancel`, `retry` and `drop` fail with `NotFound`.
- They need the capability `Agents` (below). Only an event set aside can be retried or dropped; an unfinished one is cancelled.

## On the running agent

```kavach
const bot = RefundBot.start()
bot.pause()       // nothing reaches the world: each capability call and `ask` waits
bot.resume()
bot.stop()        // this handle's events stop at their next call and stay unfinished
```

- **Pause.** While the agent is paused, each capability call and `ask` of its handlers waits before it is made, checked each second, as a call waits for a person (8.3). So nothing reaches the world, whether the event was running or sent after the pause. A request's deadline keeps running. An event that waits this way lets `start` return, as one that waits for a person does.
- **Stop.** Each later call of an event sent through this handle is refused with `Denied("RefundBot was stopped")`, and the event stays unfinished in the journal: it goes on at the next start. A send on the handle after the stop fails with the same reason. A new `start` makes a new handle.
- **Cancel** ends one event for good. A request it waits on is withdrawn, and each of its calls from then on is refused with `Denied("cancelled by anna: duplicate")`; the event ends when its handler returns. One that isn't running ends at the next start without running.
- `pause`, `resume` and `stop` need no capability: the code that holds the handle started the agent. `wait` is in 8.5.

## The command line

| Command | Does |
|---|---|
| `kavach agents list` | Each agent of the project: paused or not, and its unfinished, waiting and set-aside events, with their ids |
| `kavach agents pause <Agent> --as <name> [--reason <text>]` / `resume <Agent> --as <name>` | Pauses or resumes the agent |
| `kavach agents cancel <id> --as <name> [--reason <text>]` | Ends event `id` for good |
| `kavach agents retry <id> --as <name>` / `drop <id> --as <name>` | Retries or deletes a set-aside event |

Each acts on the agent's folder, whether a program runs the agent or not: a running program sees a pause or a cancel at the agent's next call. `--as` is required, as for `kavach approve` (10.5).

## The audit log and restarts

- Every control is written to the agent's audit log with who gave it and why: `control: paused by anna (audit)`, `control: resumed by anna`, `control: event #17 of request cancelled by anna (duplicate)`, `control: event #9 of request retried by anna`, `control: event #4 of request dropped by anna`. `pause()`, `resume()` and `stop()` in code give `by the program`.
- The order is kept in the agent's folder, and the program that runs the agent writes its line, at the agent's next call or start, so the log stays one chain (8.6).
- **A pause is kept** in the agent's folder: a paused agent starts paused, its unfinished events going on up to their first call and waiting there. A stop is not kept: it ends a handle, not the agent. Cancel, retry and drop are kept, so they hold across restarts.

## Who may control an agent

In code, the methods on the agent's type need the built-in capability `Agents`. A function that calls one without `Agents` in its `uses` is an error that names the call as written, `RefundBot.unfinished()`, not the function of `std.agents` it stands for. An agent's `can` may never list it, as with `Approvals` (8.3), so an agent can't cancel its own events or lift its own pause: `an agent can't control agents: \`Agents\` can't be in \`can\` (8.11)`. On the command line, whoever can write the agent's folder may control it, as for approvals.

## Lifecycle events

Kavach's own events have names that start with `agent.`. A program's own event names can't hold a dot, so none is taken from it: an agent may have its own `on paused` too.

```kavach
agent RefundBot {
    can Email.send

    on agent.restarted(unfinished: [AgentEvent]) ! Error {
        try Email.send("ops@example.com", `{unfinished.len()} refunds go on`)
    }
    on agent.set_aside(event: AgentEvent) ! Error {
        try Email.send("ops@example.com", `set aside: {event.id}`)
    }
    on agent.paused(by: String, reason: String) {}
    on agent.resumed(by: String) {}
    on agent.stopped(by: String) {}
}
```

- Each is optional, and takes exactly the parameters shown; another name after `agent.` is a compile error, and so are other parameters.
- `agent.restarted` runs when `start` finds unfinished events, before they go on; `agent.set_aside` runs once for each event `start` sets aside. `agent.paused`, `agent.resumed` and `agent.stopped` run when the running agent's `pause()`, `resume()` or `stop()` is called, with `by` the text `the program` and `reason` empty: `agent.paused` and `agent.stopped` just before the pause or the stop, so their own calls are made, and `agent.resumed` just after the resume. A control from the command line is in the audit log; it runs no lifecycle event.
- A lifecycle event is an event like any other: its calls go through `can`, limits, approvals and the audit log, and it is journaled. One that fails is written to the audit log; it doesn't stop the agent, and `start` goes on.
- Code can't send one: `bot.agent.restarted([])` is a compile error, as `bot` has no field `agent`.
