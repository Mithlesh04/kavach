# 0313. An agent started twice in a program is one agent

- **Status:** Accepted (a maintainer, 2026-12-17)
- **Date:** 2026-12-17
- **Changes:** [0072](0072-approvals-that-wait-across-restarts.md), [0073](0073-durable-agents-across-restarts.md), spec [8.3](../spec/08-capabilities-and-agents/03-agents.md), [8.5](../spec/08-capabilities-and-agents/05-agent-modes.md), [8.8](../spec/08-capabilities-and-agents/08-running-an-agent.md)

## Context

A second program that starts an agent is refused, as the agent's folder is locked (decision 0073). A second `start` in the same program was not. `Clerk.start()` inside a handler or a request is natural code, so programs do it. Until 1.0.0 each handle was an agent of its own on the same files:

- **Limits counted each handle's calls alone.** `sum(amount) <= 100 per day` let 200 through with two handles. The state file kept the calls of the handle that wrote last.
- **The second start ran the events under way again,** as if the program had crashed. A payment was made twice with no crash at all.
- **Both handles numbered their events from the same number,** so two payments could have one `agents.call_key()`, and a service that drops repeats drops one.

A related gap had one handle only: a limit was checked before a person was asked, and not again after. Two calls that each fit could wait at the same time, both be approved, and pass the limit together. On several cores (`spawn cores`, a server), two calls could also pass the check at the same moment.

## Decision

1. **In one program, an agent has one set of totals, one journal, one count of events and one audit log,** whatever the number of handles. It is the same agent when its name, folder and rules are the same, with a project folder or without.
2. **A start runs again only events that nobody runs.** An event under way, or waiting for a person, through another handle is left alone. One that was left behind goes on, as after a restart: its handler panicked, or the function that started its agent returned. Each such start counts, so an event is still set aside after 3.
3. **An event runs with the implementations of the handle it was sent through,** and an unfinished one with those of the start that runs it again.
4. **A call is checked and counted as one step.** When another call started since the limits were checked, they are checked again just before this one starts. So the limits also hold after a person's approval: a call that no longer fits is refused, though it was approved.
5. **A call that a panic, a time limit or a cancel stopped** is no longer under way: it frees its place (`held`), and no `ask` waits for its answer. Native code kept the place until now, so a limit such as `held <= 1` refused every later call.
6. **Each test has agents of its own** (`kavach test`): a test starts fresh. Two handles in one test are one agent.

## Consequences

- A program that started an agent twice to get a second set of limits has one set now. No one should rely on the old way: the limit was not kept.
- Giving two starts different implementations is allowed, and can surprise: when one has a fake and the other the real one, an event that a stop cut off goes on with whichever starts first. Give an agent the same implementations everywhere, best in one function that starts it.
- Two different agents with the same name in one program still share a folder, as before.
- An approved call can be refused for a limit. The audit log has both lines.
- `kavach run --hot` keeps the totals over a reload, as it keeps other state.

## Alternatives considered

- **A second `start` is a panic,** as in a second program. Safe, but `Clerk.start()` in a handler that runs twice at the same time would stop a program that is right. Nothing tells the program when the first handle is gone.
- **Count a call while it waits for a person.** Then a request that nobody answers for 7 days blocks every other call.
- **A lock from the check to the start of a call.** A rule may wait for `ask`s under way, so a lock would stop the whole agent.
