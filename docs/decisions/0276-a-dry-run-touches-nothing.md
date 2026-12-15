# 0276. A dry run reads real files and changes nothing

- **Status:** Accepted (a maintainer, 2026-12-16; the points marked for review below are proposed)
- **Date:** 2026-12-16
- **Changes:** spec [8.5](../spec/08-capabilities-and-agents/05-agent-modes.md), [8.6](../spec/08-capabilities-and-agents/06-audit-log.md), [10.5](../spec/10-modules-and-packages/05-command-line.md)

## Context

Spec 8.5 says `kavach run --dry-run` runs any program without executing capability calls. Only the program's own capabilities and `ask` were simulated. The built-in ones ran: `fs.write_text` in a dry run wrote the file, `process.run` started the program, and `net.connect` connected. A person uses a dry run to try a program safely, so this was a safety bug. The spec didn't say what a simulated read gives.

## Decision

1. **Reads of files are real.** People use a dry run to see what their real program would do, so it must find its settings.
2. **Writes go to a layer in memory over the real disk:** creating, appending, renaming, removing, folders, permissions, links and `FileWriter`s. Later reads in the same run see them. Nothing reaches the disk, temporary files and locks included.
3. **Everything else with an outside effect is simulated, never real:** the network (a `GET` as well), programs, the clipboard (reads too: it is private), windows, the secret store, actions on the machine, sound, drawing to a screen, AI models and approvals.
4. **Environment variables and the clock are read for real.**
5. **What has no simulated form is refused,** with an error that names the call: C code.
6. Each write, network call and program start prints one `[dry run]` line.

Chosen while building it, for a maintainer's review:

- A program "run" in a dry run printed nothing and ended with 0, and an action on the machine succeeds, so the run goes on along the path where things work.
- No one is asked to approve a call, even at a terminal: it is refused, as where there is no one to ask (8.3).
- The audit log's entries are printed, not written to its file (8.6 said they were written). A dry run would otherwise add made-up calls to a log that is kept as evidence.
- A fake window gets generated events that end in `Closed`, as in a generated test: a `test` block's window gets none, so a window's loop would never end.
- `[log]`'s file and collector are left out: events go to the console.

## Consequences

- A dry run is safe for any program, agent or not, and shows what it would do with its real files and settings.
- The layer (`runtime/core/src/dry_disk.rs`) finds paths itself, through links on the disk and in memory. A test makes the same random changes to a real folder and through the layer, and compares what both read.
- A new built-in capability needs a row in 8.5's table.

## Alternatives considered

- **An empty disk in memory, as a `test` block gets.** Built first. The program doesn't find its settings, so the run stops early and shows nothing useful.
- **A copy of the folder on the disk, run for real.** It writes to the disk, misses files outside the folder, and is slow for a large one.
- **Only the program's own capabilities simulated, said clearly in the spec.** Nobody expects `--dry-run` to write files.
