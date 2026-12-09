# 9.2 Structured: tasks never leak

A task cannot outlive the function that spawned it. When that function returns, any task still running is cancelled (9.6) and waited for. No task keeps running in the background unless you deliberately hand it to a long-lived owner such as an agent.

If one task fails and the error is passed on with `try`, its sibling tasks are cancelled.

A task that has ended is let go of while the function that spawned it still runs, so a loop that spawns a task for each request (a server) does not grow without end. A program that kept the task's handle can still `.wait()` for its result.
