# 0318. Waiting for an agent's unfinished events

- **Status:** Proposed
- **Date:** 2026-12-23

## Context

After a restart, `start` goes on with each unfinished event until it waits for a person, then returns; the event goes on inside the agent like a task spawned where `start` was called (spec 8.3, 8.5). When that function returns, the event is cancelled and stays unfinished. So a program that only resumes (`RefundBot.start()` and nothing else) ends before an approved call is made, and says so on standard error. There is no way to wait for those events. The form is a maintainer's choice, so this record waits for one. Nothing is built yet.

## Decision (recommended: option A)

**A. `bot.wait()`, a method of the running agent:**

```kavach
fn main() ! Error {
    const bot = RefundBot.start()       // goes on with the events of the last run
    bot.wait()                          // until each has made its call or been refused
}
```

- It waits until every event that `start` went on with after a restart has ended: its handler returned, failed or panicked. Their outcomes go to the audit log as now (8.6). It gives nothing and never fails.
- Events this program sends are not counted: their senders wait for them.
- It waits as long as the events do, up to each request's deadline (7 days by default). `bot.wait().timeout(1.hours)` (9.6) bounds it.
- A handler named `wait` becomes a compile error, as the name is the running agent's.
- Called inside the same agent's handler it would wait for itself: it then waits only for the other events.

## Consequences

- A program that resumes an agent says in one line that it wants its work finished.
- Both ways of running need a count of the events `start` went on with and a way to wait for it to reach zero (the journal already tracks events under way, `runtime/core/src/journal/under_way.rs`).
- One more method name on every running agent.

## Alternatives considered

- **B. `agents.wait()` in std.agents**, for every agent of the program. Shorter with many agents, but it hides which agent is waited for, and needs a capability or a rule for who may call it.
- **C. A program waits by default** for its agents' events before it ends. No code to write, but a program could hang for days on a request no one answers.
- **D. `RefundBot.start(wait: true)`**, which returns only when the events have ended. A setting where a call does the job, and a server could not resume and serve at the same time.
