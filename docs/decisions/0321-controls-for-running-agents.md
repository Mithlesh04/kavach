# 0321. Controls for running agents

- **Status:** Proposed
- **Date:** 2026-12-23

## Context

A durable agent keeps its unfinished events in a journal and goes on with them at the next start (spec 8.5). An event that never finishes is set aside after 3 starts. Today a person can't pause an agent, stop it, end one event for good, or decide what happens to an event that was set aside, except by editing files in the agent's folder. A program can't look at its agent's unfinished events before `start` reruns them.

A maintainer chose the controls on 2026-12-23 ([to-do, 1.1](../vision/todo.md)): pause and resume, stop and cancel, list, and retry or drop an event set aside. Each works from code and from the command line, is written to the audit log, and holds after a restart. In code, the controls are reached through the agent's own type, not its name in a string, and also work before the agent starts. Hooks let an agent act when these things happen. Their form is open, below.

## Decision

### An event's id

Each event has an id: the agent's name and the event's number, `RefundBot-17`. It is the start of its requests' ids (`RefundBot-17-2`, spec 8.3) and the number in the audit log (`request#17`, 8.6). In code an event is an `AgentEvent` (14.16):

```kavach
type AgentEvent {
    id: String              // "RefundBot-17"
    handler: String         // "request"
    shown: String           // its arguments as the audit log shows them, secret ones as <secret>
    state: EventState       // Unfinished | WaitingForPerson(requests: [String]) | SetAside(why: String)
    starts: Int             // how many times it started without finishing
}
```

### Before `start`: the agent's type

```kavach
fn main() ! Error uses Agents {
    for e in try RefundBot.unfinished() {          // unfinished and set aside, oldest first
        if e.handler == "request" and e.starts > 1 {
            try RefundBot.cancel(e.id, by: "night-job", reason: "a person will look at it")
        }
    }
    try RefundBot.retry("RefundBot-9")             // a set-aside event goes back into the journal
    try RefundBot.drop("RefundBot-4")              // a set-aside event is deleted
    const s = try RefundBot.status()
    print(`{s.unfinished.len()} left, paused: {s.paused}`)
    const bot = RefundBot.start()                  // reruns only what is left
    bot.wait()
}
```

- `unfinished()`, `status()`, `cancel`, `retry` and `drop` read and change the agent's folder (8.5). Called before `start`, they take the folder's lock as `start` does, and keep it for `start`, so no other program reruns an event in between. Called while the agent runs, they act on the running agent at once.
- They fail with `AgentError`: `NotFound(id)`, `Locked(by)` (another program runs the agent), `NoFolder` (the agent keeps no journal) and `Failed(message)`.
- An agent with no journal has no unfinished events: `unfinished()` is empty.

### On the running agent

```kavach
const bot = RefundBot.start()
bot.pause()       // no new events; running handlers wait before their next capability call
bot.resume()
bot.stop()        // running events are cancelled and stay unfinished: they go on at the next start
```

- **Pause.** A send while the agent is paused waits until it is resumed, as for a slow call (`bot.request(o).timeout(5.seconds)` bounds it, 9.6). A handler that is running waits before its next capability call or `ask`, so nothing reaches the world while paused. An approval request keeps its deadline: a request that runs out while paused is refused as before.
- **Stop.** Each running event is cancelled where it waits (9.6) and stays unfinished in the journal. Later sends on the handle fail with `stopped by <who>`. A new `start` makes a new handle.
- **Cancel** (by id) ends one event for good. Its journal entry ends with the outcome `cancelled by anna: duplicate`; a request it waits on is withdrawn; a sender still waiting gets that error. A cancelled event never runs again.
- **Retry** puts a set-aside event back into the journal with its count of starts at 0. It runs at the next start, or at once when the agent runs.
- **Drop** deletes a set-aside event. Only set-aside events can be retried or dropped; an unfinished one is cancelled.

### The command line

```
kavach agents list                                   # each agent: running or paused, unfinished, waiting, set aside
kavach agents pause RefundBot --as anna [--reason "audit"]
kavach agents resume RefundBot --as anna
kavach agents cancel RefundBot-17 --as anna --reason "duplicate"
kavach agents retry RefundBot-9 --as anna
kavach agents drop RefundBot-4 --as anna
```

The command acts on the agent's folder. When a program runs the agent, the command leaves its order in the folder, as `kavach approve` leaves an answer, and the program carries it out within a second. `--as` is required, as for `kavach approve` (10.5).

### The audit log and restarts

- Every control writes one line to the agent's audit log, with who gave it and why: `2026-12-23T08:00:00Z RefundBot control: paused by anna (audit)`, `control: event #17 of request cancelled by anna (duplicate)`, `control: event #9 of request retried by anna`.
- **Pause is kept in the agent's folder.** A paused agent starts paused: `start` returns at once and reruns nothing until it is resumed. Stop is not kept: it ends a handle, not the agent.
- Cancel, retry and drop change the journal and the set-aside file at once, so they hold across restarts by themselves.

### Who may control an agent

- In code, the controls on the agent's type need the built-in capability `Agents`, which an agent's `can` may never list, as with `Approvals` (8.3, 14.16). So an agent can't cancel its own events or lift its own pause, and a library can't do it without its caller granting it.
- The methods on a running agent (`pause`, `resume`, `stop`, `wait`) need nothing: the code that holds the handle started the agent.
- On the command line, whoever can write the agent's folder, as for approvals.

### Hooks: when the agent resumes after a crash, and on each control (a maintainer's choice)

**Option A (recommended): handlers with set names, inside the agent.**

```kavach
agent RefundBot {
    can Payments.refund, Email.send

    on restarted(unfinished: [AgentEvent]) ! Error {     // after a crash or a restart, before the events rerun
        try Email.send("ops@example.com", `{unfinished.len()} refunds go on`)
    }
    on set_aside(event: AgentEvent) ! Error {
        try Email.send("ops@example.com", `set aside: {event.id}`)
    }
    on paused(by: String, reason: String) {}
    on resumed(by: String) {}
    on stopped(by: String) {}

    on request(order: Order) ! Error { … }
}
```

- Each is optional. A handler with one of these names must take the parameters shown (a compile error otherwise), and can't be sent from outside: `bot.restarted([])` is a compile error.
- A hook is an event like any other: its calls go through `can`, limits, approvals and the audit log, and it is journaled. A hook that fails is written to the audit log; it doesn't stop the agent.
- Good: the hook sits with the agent's other rules, is checked like them, and is the same at every start. Bad: five names become reserved for handlers, and what a hook does must be in the agent's `can`.

**Option B: functions given to `start`.**

```kavach
const bot = RefundBot.start(
    on_restarted: (unfinished) => log.info(`{unfinished.len()} events go on`),
    on_set_aside: (event) => alert(event.id),
)
```

- Good: plain program code (logs, metrics) outside the agent's guardrails; no reserved names. Bad: not guarded, not in the audit log, and every `start` must repeat them; `start` grows.

**Option C: a stream of changes on the agent's type.**

```kavach
spawn {
    for change in RefundBot.changes() {
        match change {
            AgentChange.Restarted(unfinished) => log.info(`{unfinished.len()} go on`),
            AgentChange.SetAside(event) => alert(event.id),
            _ => {},
        }
    }
}
```

- Good: one form for every kind of change, fits a server's loop, and works for an agent another program runs. Bad: needs a task to read it, and changes before the reader starts are kept in a buffer of a set size or lost.

A maintainer chooses one before the hooks are built; the controls above don't wait for it.

## Consequences

- An operator can pause an agent, end a stuck event, and deal with events set aside without touching files; each step is in the audit log.
- A program can decide about unfinished events before they rerun, instead of after.
- New names: `Agents` (a capability), `AgentEvent`, `EventState`, `AgentStatus`, `AgentError` and `AgentChange` (option C) in std.agents (14.16), and `kavach agents` (10.5). Spec 8.3, 8.5, 8.6, 10.5 and 14.16 change.
- Both ways of running need a control file in the agent's folder, read when a program starts and while it runs.

## Alternatives considered

- **Controls by the agent's name in a string, `agents.pause("RefundBot")`.** A typo is found only at run time; a maintainer chose the agent's type.
- **Pause refuses new events with `Denied` instead of making them wait.** Simpler, but every sender must then retry; waiting keeps sends correct, and `.timeout(d)` gives a sender a limit.
- **Stop kept across restarts.** Then a stopped agent would need a second command to start again; pause already does that job.
- **Cancel for a set-aside event too.** Drop does that; one word for each state keeps the list short.
