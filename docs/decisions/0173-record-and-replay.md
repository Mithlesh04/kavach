# 0173. Record a run's answers from outside, and replay them

- **Status:** Accepted (a maintainer, 2026-12-05: values marked `secret` (spec 8.7) are never written to a journal; a replay that needs one stops and says so)
- **Date:** 2026-12-05

## Context

Sakshi, a chip-design evidence harness built on Kavach in its own repository, asked for runs that can be repeated exactly (to-do step 9, item 1, ask (2)): `kavach run --record run.journal` keeps what the program got from outside, and `--replay` runs it again, bit for bit, without the outside world. A sign-off run that gave a strange number must be run again as it was, to find out why, and an auditor must be able to see how a result came about.

Kavach code reaches the world only through capabilities (chapter 8). Everything else a program does is computation on what those answered. So a run is decided by its program, its arguments and the answers it got.

Kavach already uses this once. A durable agent keeps a journal ([decision 0025](0025-agents-resume-by-replaying-a-journal.md)): JSON lines with each capability call's outcome, so a handler run again after a crash gets the recorded answers back and repeats nothing. Its clock reads and waits are journaled too ([decision 0062](0062-crashes-restarts-and-clocks.md)).

## Decision

**A whole run gets the agent journal's treatment: `kavach run --record <journal>` writes every answer from outside, and `--replay <journal>` gives them back in order** (spec [10.18](../spec/10-modules-and-packages/18-recording-and-replaying-a-run.md)).

1. **The same lines as an agent's journal.** A run journal is JSON lines: a first line `{"journal":"run","version":1}`, then one line per answer, `{"call":"env(\"HOME\")","ok":"/home/ada"}` or `{"call":…,"error":…}`. These are 0025's call lines without the event's number, since a run is one event. The question is written as code with its arguments, so a difference is easy to read.
2. **One place answers.** `kavach_runtime_core::journal::run` keeps the journal for the process: `answer(call, live)` runs `live` and writes its outcome when recording, and gives the next recorded outcome when replaying. Native code can use the same module later.
3. **What is recorded in this first slice:** the wall clock, the monotonic clock, waits, random numbers (the 64 bits `std.random` draws each number from, and `tensor.random_int`'s numbers as one answer), environment variables, and file reads (`fs.read_text`, `read_bytes`, `map`, `lines`, `chunks`, `exists`, `list`), with their errors. These are the answers most programs depend on, and each takes a few lines at a place the interpreter already has.
4. **A replay never guesses.** A question other than the journal's next one, or past its end, panics at the line that asked, naming the answer's number and both questions, as 0025's rule 4 does for a handler. A replay that ends with answers left over is an error too.
5. **A replay doesn't wait.** The recorded run waited already; the wait is in the journal so that its place is checked. Other tasks still get their turn.
6. **Everything that is not a question still happens:** printing, writing files, and in this slice the network, other programs and AI models.
7. **The interpreter first.** The flags work with `kavach run`, and refuse `--native`, `--hot`, `--watch` and `--dry-run`.

**Left for the next slice**, in this order: the network's answers (`std.net`, `std.http`), other programs' output and exit codes (`std.process`), AI answers (`ask`, which an agent's journal already records), console input, time limits and `select`, native code, and keeping a replay from writing files.

## Consequences

- A run can be repeated exactly on any machine, without the files, variables or time it first saw: the journal is the evidence of what came in.
- A fixed program can be checked against the run that failed: it replays as long as it asks the same questions in the same order.
- The journal holds what was read, so it can hold secrets (environment variables, file contents). It must be kept as carefully as those. A journal written with secrets left out is an open question.
- 2026-12-05, on acceptance: secrets are left out (spec [10.18](../spec/10-modules-and-packages/18-recording-and-replaying-a-run.md#secrets)). An environment variable's line says only `"secret":true`, and a replay that reaches it stops; file contents are still kept.
- A run with many reads makes a big journal: each file read is kept whole, and each random number is a line. Smaller forms (a file's hash when it didn't change) can come later without changing the format's lines.
- A task whose turn depended on how long something outside took may ask in another order in a replay; the replay then stops at the first difference instead of giving wrong answers.

## Alternatives considered

- **Snapshots of memory or a recording debugger (as `rr` does):** exact even for threads, but tied to one build, one system and one processor family, and the recording can't be read. 0025 rejected snapshots for the same reasons.
- **A seed for everything** (random numbers and a fake clock from one number): repeats random numbers, but not the files, variables and time the run saw, which are Sakshi's evidence.
- **A separate format for runs:** two formats for one idea. The agent journal's lines already say "this call gave this".
- **Recording only capability calls of the program's own capabilities** (as agents do): misses the standard library's reads of the clock, the environment and files, which most programs depend on.
