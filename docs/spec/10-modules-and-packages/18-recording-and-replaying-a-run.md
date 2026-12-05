# 10.18 Recording and replaying a run

A run depends on what the program gets from outside: the time, random numbers, environment variables and the files it reads. `kavach run --record` writes each of these answers to a journal. `kavach run --replay` runs the program again and gives it the same answers, in the same order, without asking the outside world. So a run seen once, such as a nightly job that failed or a result someone must check, can be run again exactly, to find a bug or to show how the result came about ([decision 0173](../../decisions/0173-record-and-replay.md)).

```kavach
use std.random
use std.time

fn main() uses Console, Clock, Random {
    const roll = random.int(1, 7)
    print(`rolled {roll} at {time.now_ms()}`)
}
```

```
$ kavach run --record run.journal dice.kav
rolled 4 at 1764921600123
$ kavach run --replay run.journal dice.kav
rolled 4 at 1764921600123
```

This is the journal of durable agents (8.5, [decision 0025](../../decisions/0025-agents-resume-by-replaying-a-journal.md)) made general: there, one handler's capability calls are written down so that a restart repeats nothing; here, every answer of a whole run is.

## What is recorded

| The program asks | The journal writes it as |
|---|---|
| The wall clock: `time.now_ms()`, and `time.now()` and `time.today()` through it | `time.now_ms()` |
| The monotonic clock: `time.monotonic_ms()`, `time.monotonic_ns()` | `time.monotonic_ms()`, `time.monotonic_ns()` |
| A wait: `time.sleep`, `sleep_ms`, `sleep_ns`, a round of `for _ in time.every(…)`, `time.after` | `time.sleep()` |
| Random numbers: every function of `std.random` (14.15) | `random.bits()`, once for each 64 bits drawn |
| Random numbers in bulk: `tensor.random_int` (14.33) | `random_ints(n, from, until)`, once for all of them |
| An environment variable: `env("HOME")` (10.13) | `env("HOME")`, with `null` when it is not set; its value is a secret, never written (below) |
| A file read (14.3): `fs.read_text`, `read_bytes`, `map`, `lines`, `chunks`, `exists`, `list` | `fs.read_text("data.csv")` and so on, with what the read gave or its error |

What doesn't come from outside is not written: numbers drawn inside `random.seeded` (14.15), a frozen clock (`time.freeze`, 14.4) and the fakes of `kavach test` (11.5).

## The journal

- The journal is a file of JSON lines. The first line says what it is: `{"journal":"run","version":1}`.
- Each other line is one answer, in the order the program asked: the question, written as code, and what it gave (`ok`) or how it failed (`error`). These are the call lines of an agent's journal (8.5), without an event's number, since a run is one event.
- A file's bytes are written as base64 text. A failed read keeps the `FsError` variant and the system's reason, so the replay fails the same way.
- `--record` writes the journal as the program runs, so a run that panics or is stopped still leaves what it asked until then.

```
{"journal":"run","version":1}
{"call":"random.bits()","ok":-3264520932116482279}
{"call":"time.now_ms()","ok":1764921600123}
{"call":"env(\"REPORT_DIR\")","ok":null}
{"call":"fs.read_text(\"out/last.txt\")","error":{"variant":"NotFound","reason":"The system cannot find the file specified. (os error 2)"}}
```

## Secrets

A journal holds the values the program read, except secrets (8.7). The value of an environment variable is a secret (10.13), so it is never written. Its line says only that the answer was a secret, so the order of the answers stays:

```
{"call":"env(\"STRIPE_KEY\")","secret":true}
```

- That a variable is not set (`null`) is written, as that is not the secret.
- **A replay that reaches a secret stops.** It panics at the line that asked, as a replay that differs does. Run the program without `--replay` instead:

  ```
  panic: the replay can't go on at answer 5 of the journal run.journal: `env("STRIPE_KEY")` gave a secret, so the journal doesn't hold it. Run the program without `--replay`
    at pay.kav:10
  ```

- A file's contents are not a secret: the journal holds every file the program read, whole. Keep a journal as carefully as those files.

## Replaying

- Each question the replayed program asks takes the journal's next answer. Nothing is read from the clock, the system's random numbers, the environment or the disk.
- **A replay that differs stops.** When the program asks another question than the journal has next, or asks past its end, it panics at the line that asked, naming the answer's number and both questions. The journal is never guessed at:

  ```
  panic: the replay differs from the journal run.journal at answer 2: the journal has `time.now_ms()` there, but the program asks `env("HOME")`
    at dice.kav:6
  ```

- A replay whose program ends before it asked for every answer is an error too, with exit code 1: `error: the replay differs from the journal run.journal: the program ended, but the journal has 3 more answers, from answer 5 (`fs.read_text("b.txt")`)`.
- **A replay doesn't wait.** A wait's end is in the journal, and the recorded run waited already, so `sleep` returns at once. Other tasks still take their turn at it (9.7).
- The replay runs the program and the arguments it is given. A program changed since the recording replays as long as it asks the same questions in the same order: that is how a fix is checked against the run that failed.
- Everything that is not a question still happens: the program prints, writes files, and talks to the network, other programs and AI models for real. Recording those is not built yet (Open questions of this chapter).

## Where it works

- `--record <journal>` and `--replay <journal>` are Kavach's own flags of `kavach run`, so they come before the file: `kavach run --replay run.journal app.kav -- --day 3`.
- They work in the interpreter, for one run: not with `--native`, `--hot`, `--watch` or `--dry-run`, which say so and run nothing.
- One journal holds the whole run, every task's questions in the order they were asked. Tasks take turns in a defined order (9.7), so a replay asks in the same order, unless a task's turn depended on how long something outside took; the replay then stops at the first difference.
