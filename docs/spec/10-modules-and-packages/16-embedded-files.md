# 10.16 Embedded files

A program can take a file into itself when it is compiled: its icons, fonts, help text or SQL migrations travel inside the executable, can't go missing, and need no `Fs` to read ([decision 0152](../../decisions/0152-embedded-files.md)).

| Function | Gives |
|---|---|
| `embed(path)` | the file's contents as `Bytes` (2.13) |
| `embed_text(path)` | the file's contents as a `String` |
| `embed_dir(path)` | every file in the folder and its folders, as `{String: Bytes}` |

```kavach
const logo = embed("assets/logo.png")            // Bytes
const help = embed_text("assets/help.txt")       // String
const icons = embed_dir("assets/icons")          // {"close.png": Bytes(…), "menu/open.png": Bytes(…)}

fn main() uses Console {
    print(help)
    print(`{icons.len()} icons, the logo is {logo.len()} bytes`)
}
```

- **They are built in,** in the prelude (10.2), like `env`. A program can't define a function named `embed` of its own ([1.15](../01-basics/15-reusing-names.md)).
- **The path is written as text,** in quotes or in backticks with no `{…}`, so it is known when the program is compiled. Anything else is a compile error:

  ```kavach
  const name = "logo.png"
  const a = embed(name)                  // compile error: the path must be written as text
  const b = embed(`assets/{name}`)       // compile error: the same
  ```
- **Paths are relative to the package's root,** the folder with its `kavach.toml`, from every file of the package; a file in no project reads from its own folder. A dependency reads from its own root (10.12).

  ```
  shop/
    kavach.toml
    assets/logo.png        // embed("assets/logo.png"), from src/main.kav and from src/ui/header.kav alike
    src/main.kav
    src/ui/header.kav
  ```
- **Paths stay inside the package.** They are written with `/` on every system. An absolute path, a `\`, a `..` that leaves the root, and a link to a file outside it are compile errors:

  ```kavach
  const a = embed("/etc/passwd")         // compile error: an absolute path
  const b = embed("../secrets.txt")      // compile error: leaves the package
  const c = embed("assets\logo.png")     // compile error: write `/`
  ```
- **A missing file is a compile error** that names the path and the folder it was looked for in. So is a folder given to `embed` or `embed_text`, and a file given to `embed_dir`.
- **`embed_text` needs UTF-8.** A file that isn't valid UTF-8 is a compile error that names the path and the place of its first wrong byte; `embed` takes it as `Bytes`. The text is the file as it is: its line ends are kept.
- **`embed_dir` reads its folders too.** Each key is the file's path inside the folder, with `/`. Files and folders whose name starts with `.` are skipped. The keys are in the order of their text, so every build gives the same map, and an empty folder gives `{:}`, the empty map (1.11).

  ```kavach
  // assets/icons/close.png, assets/icons/menu/open.png, assets/icons/.DS_Store
  const icons = embed_dir("assets/icons")
  print(icons.keys())                    // ["close.png", "menu/open.png"]
  ```
- **A large file is warned about.** A call that reads more than 16 MiB gets a warning, as a large executable is slow to copy and start. It still builds.
- **Read when the program is compiled.** `kavach run` reads each file while it checks the program; a built executable holds the bytes in its read-only data and never opens the file. Its `Bytes` read them there, with no copy; `embed_text` makes a new `String` each time the expression runs, as a text literal does.
- **No capability.** The call reads nothing when the program runs, so it needs no `Fs`: a pure function and a contract may use it.

  ```kavach
  fn greeting() -> String {              // pure: no `uses`
      embed_text("assets/greeting.txt")
  }
  ```
- **The files are part of the build.** `kavach run --watch` and `kavach run --hot` (10.5) watch the files a program embeds too; a change runs the program again from its start, saying which file changed: `-- running again: assets/logo.png changed`.

## Open questions

- A way to say a large file is large on purpose, so its warning goes away.
- Patterns for `embed_dir`, such as `*.png`, and a way to take names that start with `.`.
- Whether `kavach audit` lists the files a program embeds.
