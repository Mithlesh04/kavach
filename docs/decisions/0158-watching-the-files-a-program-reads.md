# 0158. Watching the files a program reads, and saying why it runs again

- **Status:** Accepted (chosen while a maintainer was away, 2026-12-01; for review)
- **Date:** 2026-12-01
- **Changes:** spec [10.5](../spec/10-modules-and-packages/05-command-line.md) (`--watch`, `--hot`, "Files a program reads", "Each run says why") and [10.16](../spec/10-modules-and-packages/16-embedded-files.md); the interpreter (`reads.rs`, `hot.rs`, `hot_changes.rs`) and the CLI (`watch.rs`, `watched.rs`)

## Context

A UI app reads its images, fonts and styles from disk when it runs, usually under `assets/`. Until now, `kavach run --watch` and `--hot` watched only the source, `kavach.toml` and the files a program embeds (10.16). Changing a picture meant stopping the app and starting it again by hand. The UI framework asked for asset files to be watched, and for each restart to say why (to-do step 7, item 2, ask 17).

The messages also had rough edges: `--hot` said "the program's types changed" when only an embedded file had changed, and `--watch` showed an embedded file's full path. A maintainer was away and asked for the choices to be made and recorded for review.

## Decision

**1. Watch every file inside the project the program read while it ran.** The interpreter notes each path `std.fs` reads (`fs.read_text`, `fs.read_bytes`, `fs.map`, `fs.lines`, `fs.chunks`). `--hot` runs the program in its own process and asks for the list. `--watch` runs it as a child process and gives it a file to append each new path to (the variable `KAVACH_WATCH_READS`, used only between the two). No setting is needed:

```kavach
const logo = try image.decode(try fs.read_bytes("assets/logo.png"))
```

```
-- running again: assets/logo.png changed
```

**2. Except what the program changes itself.**

- A file it writes, appends to, moves, copies onto or removes is never watched, before or after the write. The interpreter notes the write before doing it, and the watcher reads its notes after it looks at the files, so it never mistakes the program's own write for a change. An app that saves the settings it read doesn't restart itself.
- A file in a folder the program watches with `fs.watch` (14.3) is the program's to handle.
- A file outside the project (the folder with `kavach.toml`, or the one file's folder) isn't watched: a system font, a file in the user's home folder.

**3. `--hot` runs the program again when a read file changes.** Values made from the old contents may be kept, so swapping is not safe. A program that wants to keep its values while an asset changes watches the folder itself with `fs.watch`, which point 2 leaves to it. This needs no new API.

**4. Every message says why, with paths from the project's root.**

| When | Message |
|---|---|
| `--watch`, any file | `-- running again: src/orders.kav changed` |
| `--hot`, bodies only | `-- functions swapped: game.kav changed` |
| `--hot`, more than bodies | ``-- running again: game.kav changed the type `Player` `` |
| `--hot`, an embedded or read file | `-- running again: assets/logo.png changed` |
| `--hot`, errors | `-- game.kav changed and has errors: the program goes on as it was` |

For a change beyond bodies, the first changed declaration is named: `changed the type`, `added the function`, `removed`, `changed the signature of`, with `and 2 more` when there are more. When the declarations are the same but the text between them changed, it says `changed more than function bodies`. Several files are listed together: `src/a.kav and assets/b.png`.

## Consequences

- An app's assets reload with no setting, in both modes.
- Each restart can be understood without guessing, and the two rough edges are fixed.
- The messages changed form, from `-- changed: X, running again` to `-- running again: X changed`. Nothing reads them but people; there are no users to break.
- A run that isn't watched pays one atomic load per file read.
- Native code (`kavach run --watch --native`) doesn't note its reads: its runtime would need the same hook. Its source, `kavach.toml` and embedded files are watched as before.
  - Note (2026-12-08): built since. Both engines note their reads through `runtime/core/src/reads.rs`, so `run --watch --native` reruns on a file the program read too (spec 10.5).
- A file read through a C library, or by another program the program starts, isn't seen.

## Alternatives considered

- **A setting, `[run] watch = ["assets/**"]`.** Clear and works for native code too, but every app must write it, a one-file program has no `kavach.toml`, and it watches files the program never reads. It can still be added later for files a program reads outside `std.fs`.
- **Both a setting and noted reads.** More to explain for little gain now.
- **Watching the whole project folder.** Simple, but a program that writes logs or a database inside the project would run itself again without end.
- **An event for a program running hot, such as `app.reloaded(path)`.** It needs a new API and a place in every program's loop. `fs.watch` already gives a program the changes of the folders it chooses, and point 2 makes `--hot` leave those to it.
- **Naming the changed declaration by comparing the whole program text.** That says only that something changed; comparing declaration by declaration names it.
