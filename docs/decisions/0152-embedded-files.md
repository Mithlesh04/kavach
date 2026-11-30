# 0152. Embedded files: `embed`, `embed_text` and `embed_dir`

- **Status:** Accepted (a maintainer's choice, 2026-11-30)
- **Date:** 2026-11-30
- **Changes:** spec [10.16](../spec/10-modules-and-packages/16-embedded-files.md) and the prelude (10.2); the checker, the driver, the interpreter, the KIR and both native backends

## Context

A desktop app ships icons, fonts, shaders and translations; a command-line tool ships its help text and templates; a server ships its SQL migrations. Today a Kavach program reads them with `std.fs` when it runs. Then the files must be copied beside the executable, the program needs `Fs`, and a missing file is found by the user, not by the compiler.

The UI framework asked for files put into the executable (to-do step 7, item 2, ask 15). A maintainer chose the form (2026-11-30): `embed("path")` gives a file's contents as `Bytes`, read when the program is compiled, from inside the project only; `embed_text(path)` gives a `String`; `embed_dir(path)` gives a `{String: Bytes}`. Go's `//go:embed` and Rust's `include_bytes!` do the same. This record settles the details the maintainer left open.

## Decision

```kavach
const logo = embed("assets/logo.png")            // Bytes
const help = embed_text("assets/help.txt")       // String
const icons = embed_dir("assets/icons")          // {String: Bytes}, keys like "close.png"

fn main() uses Console {
    print(help)
    print(`{icons.len()} icons, logo {logo.len()} bytes`)
}
```

- **Three prelude functions, not a module.** They are built in, like `env`, which reads outside data when the program runs; no `use` is needed. A module such as `std.app` holds code that runs; these run only in the compiler, and are as useful to a library, a tool or a server as to an app. `std.reflect` is a module because it defines Kavach types (`Member`) and reads them back; `embed` needs none. A program's own `fn embed` hides the built-in one, as with every prelude name.
- **The path is written as text**, in quotes or in backticks with no `{…}`, so it is known when the program is compiled. A template with `{…}`, a variable or any other expression is a compile error.
- **Paths are relative to the package's root**, the folder holding its `kavach.toml`; for a file in no project, its own folder. Go uses the file's folder instead. In Kavach, code lives in `src/` and assets usually beside it (`assets/`), so the root gives one short path that means the same file from every module, a module can move between folders without its paths changing, and `kavach.toml`'s own paths (`[env] file`, a dependency's `path`) are read from the same folder. A dependency's paths are read from its own root.
- **Paths stay inside the package.** They use `/` on every system; `\` is a compile error, so a program builds the same everywhere. An absolute path is a compile error, and so is `..` that would leave the root. A link that points outside the root is refused too: the compiler checks the real path.
- **A missing file is a compile error** that names the path as written and the folder it was looked for in. A folder given to `embed` or `embed_text`, or a file given to `embed_dir`, is one too.
- **`embed_dir` reads the folder and its folders, recursively.** Each key is the file's path inside the folder, with `/` (`"icons/close.png"` for `assets/icons/close.png` read through `embed_dir("assets")`). Names that start with `.` (`.DS_Store`, `.git`, `.gitkeep`) are skipped, files and folders alike, as Go skips them. The keys are in order of their text, so two builds give the same map. An empty folder gives `{}`.
- **`embed_text` needs UTF-8.** A file that isn't valid UTF-8 is a compile error naming the path and the first wrong byte's place. The text is the file as it is: line ends and a byte-order mark are kept.
- **A warning past 16 MiB.** One call that reads more than 16 MiB is warned about, as a large executable is slow to copy, load and start; it still builds. There is no limit of Kavach's own beyond that.
- **The files are part of the build.** `kavach run --watch` and `kavach run --hot` also watch the files a program embeds, and a change runs the program again from its start (values made from the old data may be kept). `kavach build` has no build cache today: each build reads the files again. The language server reports a missing file like any other compile error.
- **Read once, when the program is checked.** The interpreter gets the data from the checked program, so `kavach run` reads each file when it compiles the program, not when the call runs. Native code puts the bytes in the executable's read-only data, once per distinct file. Making the value copies them into a new `Bytes` or `String` each time the expression runs, as a text literal does; nothing is copied when the program starts. A module's `const` makes it once.
- **No capability.** Reading happens while compiling, so the call needs no `Fs` when the program runs: a pure function and a contract may call it.

## Consequences

- An app is one file: its assets can't go missing, and it needs no `Fs` to read them.
- The compiler reads files outside `src/`, so a build depends on them. Only files inside the package are read, so a dependency can't read the program's files or a user's home folder.
- An executable grows by the size of what it embeds. The warning past 16 MiB says so.
- `Bytes` always owns its memory, so a large file embedded and used many times is copied each time its expression runs. A `const` avoids that.

## Alternatives considered

- **`app.embed(...)` in `std.app`.** Needs a `use` for a compiler feature, and suggests it is only for apps.
- **A tagged literal (`embed"assets/logo.png"`, 10.15).** Tagged literals are for text a package's checker reads, giving a record of the package's own type; a file's contents are different, and three tags would need three types.
- **Paths relative to the file, as Go and Rust do.** Moving a module would break its paths, and assets beside `src/` would need `../`.
- **`embed_dir` with only the folder's own files**, as Go does without a pattern. A UI's assets come in folders (`icons/`, `fonts/`), and a second call per folder is busywork.
- **A hard size limit.** A model's weights or a game's data may be large on purpose; a warning says what it costs without refusing.
- **Bytes that point into the executable without a copy.** Every `Bytes` operation in the runtime would need a second kind of storage. Left for later (open question in 10.16).
