# 0276. A dry run touches nothing outside the program

- **Status:** Proposed
- **Date:** 2026-12-16
- **Changes:** spec [8.5](../spec/08-capabilities-and-agents/05-agent-modes.md), [10.5](../spec/10-modules-and-packages/05-command-line.md)

## Context

Spec 8.5 says `kavach run --dry-run` runs any program without executing capability calls. Only the program's own capabilities and `ask` were simulated. The built-in ones ran: `fs.write_text` in a dry run wrote the file, `process.run` started the program, and `net.connect` connected. A person uses a dry run to try a program safely, so this was a safety bug. The spec didn't say what a simulated read gives.

## Decision

1. Every built-in capability that can change or read something outside the program gets the fake a `test` block gets from `with Fs = fake` (11.5, 11.8): `Fs`, `Net`, `Env`, `System`'s events, languages and fonts, and the devices a test always has faked (`Clipboard`, `Window`, `Input`, `Serial`, `Audio`, `Microphone`, `Keychain`).
2. Reads are simulated too. The disk is empty at the start, and what the program writes it reads back.
3. What has no fake is refused, with the error the call has: starting a program, and every action of `System.critical.write`.
4. `Console`, `Clock`, `Random` and `Gpu` are real, and so are the machine's facts: none of them changes anything outside the program.
5. A fake window gets generated events that end in `Closed`, as in a generated test. A `test` block's window gets none, so a dry run of a program with a window's loop would never end.
6. Each built-in call that would have changed something, reached the network or started a program is printed as a `[dry run]` line.
7. `[log]`'s file and collector are left out. The audit log's file is written, since 8.6 promises it, but not sent.

## Consequences

- A dry run is safe for any program, agent or not.
- A program that needs a real file or a real server to get anywhere stops early in a dry run, with the error it would give on a machine without them.
- The same fakes serve tests and dry runs, so there is nothing new to keep up to date. A new built-in capability needs a row in 8.5's table.

## Alternatives considered

- **Real reads, simulated writes.** A dry run would go further on real files. But a read can be private (a key, the clipboard), a file written would not be read back unless the two were mixed, and 8.5 promises that no call is executed.
- **Only the program's own capabilities, said clearly in the spec.** Nobody expects `--dry-run` to write files.
- **Real environment variables.** They hold keys. A program would then carry real keys into a run that is meant to touch nothing.
