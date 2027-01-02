# 10.5 Command line

| Command | Does |
|---|---|
| `kavach new my-app` | Create a project |
| `kavach ai-rules [--append]` | Write the rules for AI tools, `AGENTS.md` and `CLAUDE.md`, in a project that is already there (13.16) |
| `kavach run` | Compile quickly and run (a project, or one file: 10.9) |
| `kavach run --dry-run` | Run and change nothing outside the program: files are read for real, writes go to memory, and other capability calls are simulated (8.5) |
| `kavach run --native` | Compile to machine code first, as `build` does, then run |
| `kavach check [file]` | Only check the program for errors and warnings, without running it (13.6): the same errors `kavach run` stops on; `--format json` gives one JSON line per message, with `--context` the line of code too |
| `kavach run --record <journal>` / `kavach run --replay <journal>` | Run, writing down what the program gets from outside (the clock, random numbers, environment variables, files read); or run again with the answers the journal holds (10.18) |
| `kavach run --watch` | Run, and run again each time a `.kav` file, `kavach.toml`, an embedded file or a file the program read changes: the running program is stopped first (below) |
| `kavach run --hot` | Run, and swap in each function changed in a `.kav` file while the program goes on, keeping its values (below); `kavach run --hot --native` does it in native code |
| `kavach build` | Compile to an executable file (a project, or one file: 10.9). The program may be running while it is built again: on Windows, whose running programs can't be overwritten, the old file is set aside and removed by a later build |
| `kavach build --release` | A release build: only the contracts `[build.release]` asks for (7.4), and warnings stop it (12.7) (below) |
| `--env-file <path>`, `--env NAME=value`, `--no-env-file` | On `run`, `test` and `build`: which `.env` file and which single variables the program gets (10.13) |
| `kavach build --lib` | Compile a library into a shared library with a C header, for other languages (10.10) |
| `kavach build --bundle` | Write the program as an app for this system, with its menu entry or app folder and its icon (10.17) |
| `kavach build --compress` / `--compress=max` | Write a smaller executable, packed without losing anything; it unpacks itself when it starts (below) |
| `kavach run --tracy`, `kavach build --tracy` | Run or build the program with Tracy's client, so the Tracy profiler shows its spans, tasks and GPU work live (14.12) |
| `kavach run --watch-nan`, `kavach build --watch-nan` | Run or build the program with the NaN watch: the first float operation that gives `NaN` panics, naming it (5.9) |
| `kavach test` | Run generated and hand-written tests (chapter 11); those that reach C run in native code (11.2) |
| `kavach fmt [files or folders] [--check]` | Set the layout of the `.kav` files given, and of every `.kav` file in the folders given; with none, of the project's `src/` and `tests/`, and of each member of its workspace (10.14, 12.7). `--check` only lists the files not formatted. An option it doesn't know, or a path that is neither a `.kav` file nor a folder, is an error: nothing is written |
| `kavach add <name> --path <folder>` / `kavach add <name> --git <url> [--tag T \| --branch B \| --rev C] [--dir <folder in it>] [--unsafe]` | Add a dependency, fetch it, write the capabilities it uses into its `can` and write `kavach.lock` (10.12). For a package that uses `unsafe`, allowed with `--unsafe`, it also says on standard error, as everything it reports, that the package may do anything: `geometry: unsafe = true: may do anything, its unsafe code and C are not checked` |
| `kavach update` | Fetch every git dependency again at the tag, branch or commit `kavach.toml` asks for, and rewrite `kavach.lock` with new sums of their files (10.12) |
| `kavach audit [--fail-on-unsafe] [--format json]` | List unsafe code, revealed secrets and capability use across all dependencies: the functions of the program and of its dependencies, not the standard library's, whose capabilities show on the functions that call them. It also lists each package's default capabilities (8.1, rule 7), each with the functions that use it: `audit-demo: Console (used by charge, main)`, or `none` for a package with `default = []`. Under unsafe code it lists each dependency allowed `unsafe`, which may do anything whatever its `can` says (10.12): `geometry: unsafe = true: may do anything, its unsafe code and C are not checked`. With `--fail-on-unsafe`, exit code 1 when it lists any unsafe code, such a dependency too, so CI can refuse it. Last, each file with a length limit of its own (12.1): `src/tables/unicode.kav: limit 3000, not 500 (has 2804 lines)`. `--format json` gives one JSON line for each thing listed, and none for an empty list: `{"list":"unsafe code","file":"src/main.kav","line":7,"what":"unsafe block"}`, without `file` and `line` for what has no place in the code |
| `kavach audit verify <log> [--key <public key>]` | Check an agent's audit log (8.6): each record carries the hash of the one before, and with `--key` (base64), each is signed by that key. Exit code 0 when it holds, 1 at the first record that breaks, with its number and line |
| `kavach approvals` | List the requests a project's agents wait on: number, call, role, when asked, until when (8.3) |
| `kavach approve <id> --as <name>` / `kavach deny <id> --as <name> [--reason <text>]` | Answer one; the program waiting sees it within a second, or the next start finds it (8.3) |
| `kavach agents list` / `pause` / `resume` / `cancel` / `retry` / `drop` | Control a project's agents: list them with their events, pause or resume one, end an event for good, retry or delete one set aside (8.11) |
| `kavach fix <file>:<line> [--option N]` | Show the ways to fix the crash generated tests find on that line, or write one of them into the file (11.10) |
| `kavach audit --panics [--format json]` | List every place that can panic, and what generated tests and contracts show of it. Exit code 1 when one crashes (11.10) |
| `kavach proto` | Write the `.proto` file for a program's types, so other languages' gRPC tools can talk to it (14.14) |
| `kavach svd <file.svd>` | Print a Kavach module of typed register blocks for the chip a CMSIS-SVD file describes (6.5) |
| `kavach fix [files or folders]` | Apply safe fixes: compiler suggestions, a tag checker's fix for its literal (10.15), what is gone from Kavach written the new way (12.7), deprecations (12.6), names in the wrong style renamed with every use (1.5), edition upgrades (10.8). To the `.kav` files given and every `.kav` file in the folders given; with none, to every `.kav` file in `src/` and `tests/` of the project, and of each member of its workspace (10.14). It prints a line for each fix, then how many each file got: `src/main.kav: 3 fixes` |
| `kavach outline <place>… [--short]` | Declarations without function bodies, or one line for each (13.3) |
| `kavach query callers\|uses\|fails\|type\|find <name> [file or folder] [--all]` | Ask the compiler where a name is used, what can touch a capability or fail with an error, a type's members, or declarations by name (13.2) |
| `kavach context <name> [file] [--budget N]` | A declaration's code plus what it uses, within a token budget (13.4) |
| `kavach mcp` | Serve `query`, `outline`, `context`, `check`, `test` and `run` to AI assistants over MCP, on stdin and stdout (13.8) |
| `kavach edit replace <name>` / `kavach edit add-field <type> "<field>"` | Change one declaration by its name, checked before it is saved (13.5) |
| `kavach move <from> <to>` (`mv`) | Move or rename a file, a folder or a module, or move a declaration to another module; every use follows (13.13) |
| `kavach delete <file or folder>` (`rm`) | Delete files nothing else uses (13.13) |
| `kavach rename <name> <new name>` | Rename a declaration and every use of it, checked before it is saved (13.5) |
| `kavach api check` | Find breaking changes in what a library offers since its last release (12.5); `--against <ref>` compares with another git tag, branch or commit |
| `kavach repl` / `kavach eval` | Try code interactively or evaluate one expression (10.9), in a project with its modules (13.14) |
| `kavach test <place>` | The tests of one module, function or `test` block, named as in 13.13 (13.14) |
| `--short` (`run`, `test`, `check`, `eval`) / `kavach output` | A short answer, and the whole output kept to read parts of it later (13.14) |
| `kavach --version` | Print the compiler's version and the commit it was built from: `kavach 1.0.0 (commit 8f8ae051)` |
| `kavach version <program>` | Print what built an executable: its package's name and version, the compiler's version and commit, and when, for which system and with which options it was built (below) |
| `kavach lsp` | Language server for editors, on stdin and stdout: errors as you type, with the same messages as `kavach check` and quick fixes, checked file by file (13.12); the type of what is under the cursor (hover); where a name is declared (go to definition); and the names in scope, or after a `.` the fields and methods of the value (completion) |
| `kavach <command> --help` | Print that command's usage (`-h` too); `kavach --help` prints them all |

Not built yet: `repl` (a Phase 3 tool, [roadmap](../../vision/roadmap.md)). Until then it says it is not built, with exit code 2. `kavach fix`'s edition upgrades wait for a second edition (10.8).

`kavach new my-app` creates the folder `my-app` with the layout of 10.3: a `kavach.toml`, a `src/main.kav` that prints a greeting, a `.gitignore` for `.kavach/`, and the rules for AI tools, `AGENTS.md` and `CLAUDE.md` (13.16). The name must be lowercase `kebab-case`.

Inside a project (a folder with `kavach.toml`, or any folder below it), `run`, `build`, `test` and `check` without a file work on the project: its `src/main.kav`. So do `audit` and `proto`. A library has no main file: `check`, `test`, `audit` and `proto` take its `src/lib.kav`, and `run` and `build` say that it is a library. Arguments after `--` go to the program: `kavach run -- --verbose`.

**A module's file** may be given to any of them, and the command works on it as part of its project: the program is the project's, with its main file as the start. So `kavach check src/orders.kav` gives the errors `kavach check` gives, `kavach outline src/orders.kav` prints that file, and `kavach test src/orders.kav` runs that module's tests (11.9). A project with no main file, such as a library, has no other start, so there `kavach run src/demo.kav` runs the file given.

```
$ kavach check src/orders.kav
src/orders.kav: no errors
```

**On `run`, Kavach's options come before the file, the program's arguments after it.** Only `--fn name` follows the file (10.9). `kavach run --native report.kav --limit 5` compiles `report.kav` to native code and gives it `--limit 5`. Python's command line works the same way. The program reads its arguments with `std.cli` (14.6).

A program that doesn't use `std.cli`, in its own code or in a package's, reads no arguments. An argument after its file is then a mistake, such as an option of Kavach in the wrong place. It is an error with exit code 2, and nothing runs:

```
$ kavach run hello.kav --natvie
error: nothing in hello.kav reads the argument `--natvie`: Kavach's own options come before the file: `kavach run --native …` (spec 10.5)
```

Arguments after `--` are always given to the program, and are never an error.

`run` and `build` need a place to start: a `fn main`, or top-level statements (1.3). A file that only declares, such as one with only `test` blocks, is an error: `error: orders.kav has no `fn main` and no statements, so there is nothing to run; `kavach test` runs its tests`. So is a module of an application. (`kavach run file --fn name` needs none, 10.9.)

**Exit codes.** One rule holds for every command (a maintainer, 2026-12-10):

| Code | When |
|---|---|
| 0 | The command did what it was asked |
| 1 | The command ran and found problems: errors from `check` (or from `run`, `build` or `test` before they start), failed tests, files `fmt --check` finds not formatted, a file that doesn't exist, a wrong setting in `kavach.toml`, a name `kavach new` refuses or a folder it would overwrite, a name or a package `kavach add` can't use, a request `approve` or `deny` doesn't find waiting, code with errors given to `outline`, `query`, `context` or `proto`, a file `version` finds no build in |
| 2 | The command line is wrong, so nothing ran: a command `kavach` doesn't know, an option a command doesn't take (`--bogus`), an argument missing or extra, an option's value it can't read (`--budget lots`), options that don't go together (`kavach add geometry --path ../geometry --tag v1`), a command that isn't built yet |
| 3 | The program is right, but Kavach couldn't build it: the linker failed, a library for this system is missing (as from `[c] libraries`, 10.7), or native code doesn't have a feature yet *(proposed, for a maintainer's review)* |

`kavach run` ends with the program's own code instead (101 for a panic, 5.8).

A command `kavach` doesn't know is an error that names the closest one, and a known command given arguments it doesn't take prints its own usage. Both go to standard error and end with exit code 2:

```
$ kavach chek app.kav
error: unknown command `chek`; did you mean `check`?
`kavach --help` lists the commands
```

The command another tool has for the same job is named too, and so is a part that is missing or in the wrong place: `kavach init shop` says to write `kavach new shop`, `kavach app.kav` says `kavach run app.kav`, and `kavach build app.kav --release` says that `--release` goes before the file. `kavach help run` is `kavach run --help`.

`kv` is a short alias for `kavach`.

**A program's version.** Every executable `kavach build` writes carries, as text inside it, its package's `name` and `version` (10.4), the version and commit of the compiler that built it, and how it was built. `kavach version` prints them, so a program found on a server, or the program that trained a model, can be traced to its source and its build:

```
$ kavach version .kavach/bin/my-app
my-app 0.1.0
built by kavach 1.0.0 (commit 8f8ae051)
built 2026-11-23T09:41:07Z for x86_64-linux with --tracy
```

- The third line gives when `kavach build` ran, as a moment in UTC; the system the program runs on, as `<processor>-<system>` (`x86_64-windows`, `aarch64-macos`); and the options that change what is built: `--tracy`, `--watch-nan` (given, or set in `kavach.toml`), `--compress` or `--compress=max`, and `KAVACH_BACKEND=cranelift` (10.11). Without them, the line ends after the system.
- With `SOURCE_DATE_EPOCH` set to a whole number of seconds since 1970, as tools for repeatable builds set it, the moment is that one instead of the clock's, so building the same source again doesn't change the text.
- `kavach run` keeps no executable, so a program run that way has the first two lines only.

`kavach run --watch` looks at the project's `src/` folder (or the folder of the one file given), its `kavach.toml`, the files the program embeds (10.16) and the files it reads while it runs (below), a few times a second. When one changes, it stops the running program, says why, and starts it again; a program that ended waits for the next change. It stops when you press Ctrl+C. However it ends, also when it is killed, the program it runs ends with it. It is for working on a program, not for running one in production.

```
$ kavach run --watch
-- running again: src/orders.kav changed
-- running again: assets/prices.json changed
```

`kavach run --hot` runs the program, and when a `.kav` file changes, checks the program again and swaps in its new functions without stopping it, keeping every value it has: a game keeps its level, its player and its window while you change how it moves. Each call made after the change runs the new code; code already running goes on as it was, so a loop in `main` that calls `update(state)` each frame runs the new `update` from the next frame on.

```
$ kavach run --hot game.kav
-- functions swapped: game.kav changed
-- running again: game.kav changed the type `Player`
```

- Only function bodies may change, and a record type's fields (next). When a type, a function's parameters or result, an agent, a capability, a `use` or the standard modules the program uses change, the values can't be kept: the program stops and runs again from its start, as `--watch` does, and the message names the first thing that changed: changed the type `Player`, added the function `jump`, changed the signature of `update`, removed `use std.fs`; with "and 2 more" when there are more.
- **A record type's fields may change** and the values stay. Fields are matched by name. A field added with a default (2.4) is in every value of the type the program has, holding its default, worked out once, at the change; a field removed is gone from them; fields moved are in their new order. Anything else about the type changing runs the program again from its start: a field's type, an invariant, a method's signature, a union's variants, or a field added with no default, as the values have nothing to put there; the message says: added the field `shield` to `Player` with no default. Code already running, such as the loop in `main`, still uses the fields it was written with: when it reads or sets a field the change removed, the program runs again from its start, and the message says: removed the field `speed` of `Player`, which running code uses (for a maintainer's review; [decision 0212](../../decisions/0212-hot-reload-when-fields-change.md)).

  ```kavach
  type Player {
      x: Float
      hp: Int = 100      // added while the game runs: each player has 100 hit points
  }
  ```
- A change to a file the program embeds or reads runs it again from its start too, as values made from the old contents may be kept: `-- running again: assets/logo.png changed`.
- A change with errors is shown, and the program goes on with the code it had: `-- game.kav changed and has errors: the program goes on as it was`.
- Tasks already running go on with their code; tasks started later run the new code.
- A changed `gpu fn` body (15.3) rebuilds the pipelines that use it, at their next draw, and nothing else starts again: the program keeps its pipelines, windows, canvases and textures, and its next frame draws with the new shaders. A pipeline made after the change is made from the new code.

  ```kavach
  gpu fragment fn paint(s: Spot) -> (Float32, Float32, Float32, Float32) {
      (1.0, 0.0, 0.0, 1.0)      // changed to (0.0, 1.0, 0.0, 1.0): the next frame is green
  }
  ```
- It is for working on a program.

**Running hot in native code.** `kavach run --hot` runs the program in the interpreter; `kavach run --hot --native` runs it in native code, as `kavach run --native` does, for a program that calls C (10.7), which the interpreter can't. Everything above holds for both, with the same messages:

- Each function changed is compiled again, and each call made after the change runs its new code. Code already running goes on as it was, and so does a lambda made before the change; a call it makes runs the newest code.
- The C libraries the program loaded stay loaded, with their state: a physics world made in C before the change is the same world after it. A change that calls a package's C function, or reads its C variable, that the program didn't use before runs it again from its start, as the library is built with what the program uses: `-- running again: game.kav uses C it didn't use before`.
- One more change runs the program again from its start: one whose bodies make a kind of value the program didn't make before, such as its first `[Point]` or `(Int, String)`, since native code knows each kind of value by a number given as it is compiled. So may a change to which module constants kept once per thread (1.13) the bodies read, as each has a number too. The message says so: `-- running again: game.kav changed the kinds of values it makes`.
- A change with the first `spawn cores` (9.8) the program can reach runs it again too, as only a program's start can give it a worker for each core: `-- running again: game.kav spawns its first task on every core`.
- A record type's fields changing runs the program again from its start too, naming the type, as native code places each field of a value where the program was compiled to find it (for a maintainer's review).
- Native code running hot calls its functions through a table, with no inlining between functions, so it runs a little slower than `kavach run --native`.

```
$ kavach run --hot --native game.kav
-- functions swapped: game.kav changed
```

The choices are in [decision 0211](../../decisions/0211-native-hot-reload.md).

**Files a program reads.** An app reads its images, fonts and styles when it runs, so `--watch` and `--hot` watch them too, with nothing to set up: each file the program reads with `std.fs` (`fs.read_text`, `fs.read_bytes`, `fs.map`, `fs.lines`, `fs.chunks`, 14.3) is watched from the moment it is read, and a change runs the program again.

```kavach
use std.fs
use std.image

fn main() ! Error uses Fs {
    const logo = try image.decode(try fs.read_bytes("assets/logo.png"))
    print(`{logo.width} × {logo.height}`)
}
```

```
$ kavach run --watch
200 × 80
-- running again: assets/logo.png changed
400 × 160
```

- **Only files inside the project:** under the folder with its `kavach.toml`, or the one file's folder. A system font or a file in the user's home folder isn't watched.
- **Not a file the program writes.** A file it writes, appends to, moves, copies onto or removes while it runs (with `std.fs`, or a `FileWriter`) is its own, and isn't watched, before or after the write: an app that saves its settings doesn't run itself again.
- **Not a file in a folder the program watches itself** with `fs.watch` (14.3): its changes are the program's to handle. So a program running hot keeps its values while an asset changes by reading it again itself:

  ```kavach
  const changes = try fs.watch("assets")
  let sprite = try fs.read_bytes("assets/player.png")
  while true {
      if changes.poll().any(c => c.path == "assets/player.png") {
          sprite = try fs.read_bytes("assets/player.png")   // the game goes on
      }
      draw(sprite)
  }
  ```
- **In both engines.** `kavach run --watch --native` follows the files a program reads in native code as the interpreter does. A program built with `kavach build` notes nothing: only a program that `kavach run --watch` starts is followed.

**Each run says why.** Every message names the files that changed, from the project's root (or the one file's folder), with `/` on every system: `src/orders.kav`, `assets/logo.png`. Several files changed at once are listed together: `-- running again: src/a.kav and assets/b.png changed`. The choices are in [decision 0158](../../decisions/0158-watching-the-files-a-program-reads.md).

A program built from one file (10.9) has the file's name and no version. With `version_flag = true` under `[build]` in `kavach.toml`, the program answers `--version` itself: run with that one argument, it prints the same lines and ends with exit code 0, before `main` runs. This holds however it runs: `kavach run -- --version`, `run --native` and the built executable. Without the setting, `--version` is an argument like any other, for the program to read.

**An icon and a manifest on Windows.** On Windows, `kavach build` gives the executable a manifest: it runs as the user who starts it, with no administrator prompt; it is sharp on high-DPI screens (per-monitor DPI awareness); and it may use paths longer than 260 characters. With `icon = "assets/icon.png"` under `[build]` in `kavach.toml`, the executable also has that icon, which Explorer and the taskbar show:

```toml
[build]
icon = "assets/icon.png"      # a PNG of at most 256 × 256 pixels
```

The path is relative to `kavach.toml`. A file that isn't a PNG, or one larger than 256 × 256, is an error that says so, from every command that reads the project (10.17). Kavach writes the Windows resources itself, so no Windows SDK is needed ([decision 0120](../../decisions/0120-windows-icon-and-manifest.md)). Other systems give a program its icon outside the executable (a `.desktop` file on Linux, an app bundle on macOS), which `kavach build --bundle` writes (10.17); a plain `kavach build` there checks the setting but doesn't use it. The executable's version information, which Explorer shows beside the icon, is in 10.17.

**No console window on Windows.** A program that shows a window doesn't want a console window beside it. With `console = false` under `[build]`, `kavach build` makes it a Windows window program: it starts with no console window, and what it prints goes nowhere, as nothing shows it. A panic still ends it, and goes to the crash reports of `std.app` when the program asks for them (14.30). The default is `true`. Other systems have no such kind of program, so there the setting is checked, and used only in a Linux bundle's `.desktop` file (10.17).

```toml
[build]
console = false
```

**A packed executable.** `kavach build --compress` writes the program packed, with nothing lost: a little under half its size (deflate), or about a third to two fifths with `--compress=max` (xz). Run, it unpacks itself into a cache folder and runs the unpacked copy, which behaves exactly as the program built without `--compress`: the same output, exit code, arguments and environment, and the same messages for panics and errors. The copy is named by a hash of its contents, so the first start unpacks it (a few milliseconds with `--compress`, tens of milliseconds with `--compress=max`) and later starts run it at once; deleting the cache folder is always safe. The folder is `KAVACH_UNPACKED` when set, else `%LOCALAPPDATA%\Kavach\unpacked` on Windows, `~/Library/Caches/kavach/unpacked` on macOS, and `$XDG_CACHE_HOME/kavach/unpacked` (or `~/.cache/kavach/unpacked`) elsewhere. `kavach version` reads a packed program too.

```
$ kavach build --compress hello.kav -o hello
$ ./hello
hello
```

Some antivirus tools distrust programs that unpack themselves, which is why packing is asked for, not done by default.

A built program also carries which runtime operations its compiler knew, and which copy of Kavach built it. Linked with a runtime library from another Kavach (an old copy, another copy's left in a shared build folder, or `KAVACH_RUNTIME_LIB` pointing at one), it stops at its start with exit code 2 and a message saying so, instead of calling the wrong operations.

**Debug and release builds.** Each command makes one kind of build ([decision 0258](../../decisions/0258-debug-and-release-builds.md)):

| Command | Kind | Contracts (7.4) | Error trace (5.8) | Warnings (12.7) | Symbols |
|---|---|---|---|---|---|
| `kavach run` | debug, interpreted | every one | printed | printed | none needed: the interpreter knows each line |
| `kavach run --native` | debug, machine code in memory | every one | printed | printed | the program's line table, for panics and the error trace; none for debuggers yet |
| `kavach build` | optimized | every one | no | printed | the symbol file (below) |
| `kavach build --release` | release, optimized | `[build.release] contracts`: `pub` functions' and invariants by default | no | stop the build | the symbol file (below) |
| `kavach build --debug` | for a debugger, not optimized | every one | no | printed | the symbol file, with every variable's value (below) |

`--release` comes before the file, as `--compress` does, and goes with the other `build` options: `kavach build --release --bundle`. `kavach version` lists it among the program's options.

```
$ kavach build --release
built .kavach/bin/shop
```

**Without LLVM's tools.** `kavach build` optimizes with LLVM, whose tools an installed Kavach carries, or rustup's `llvm-tools` gives, or `KAVACH_LLVM_BIN` points at (10.11). When they are missing, Cranelift builds the program, which runs slower, and one note line says so, so the slower program is no surprise:

```
$ kavach build
note: LLVM's tools aren't installed (`rustup component add llvm-tools`), so Cranelift builds this, less optimized
built .kavach/bin/shop
```

**Symbols for profilers and debuggers.** Every program and library `kavach build` writes has a symbol file beside it, with no flag: `game.pdb` beside `game.exe` on Windows, which Visual Studio, WinDbg, PIX, RenderDoc and Superluminal read, and `game.debug` beside `game` on Linux, which perf, gdb and `addr2line` read. With it, a profiler or a debugger names each of the program's functions and the line each machine instruction came from. The executable holds only the symbol file's name and a value that ties the two together, so it is as small as before, runs the same, and is shipped without the symbol file. A choice for a maintainer's review: always, rather than only with a `--debug` flag ([decision 0213](../../decisions/0213-symbols-beside-the-program.md)).

```
$ kavach build game.kav
built game
$ ls
game  game.debug  game.kav
$ perf record ./game && perf report    # Kavach's functions, by name and line
```

- A function is named as a crash report names it (14.30): `fib`, a method without its type, in the symbol table (which perf reads) as in the line tables. Where two functions have one name, or a function has a name the system's code has (`main`), the symbol adds the function's number after a dot (`main.0`). Each instruction keeps its line through LLVM's optimizations; code a call was inlined into shows both the call's line and the inlined function's.
- Variables: the symbol file names each parameter and variable of a function and says where its value is. An optimized program keeps few of them, so a debugger often says "optimized out"; and it describes numbers, `Bool` and `Char` only, never one that holds a secret (8.7).
- `kavach build --debug` makes a program for a debugger ([decision 0322](../../decisions/0322-a-build-for-a-debugger.md)): LLVM doesn't optimize it and the optional passes (10.11) don't run, so each line and each value is there. Numbers, `Bool` and `Char` show as they are; every other value shows as C text that the program keeps beside the variable and writes each time it is given a value ([decision 0325](../../decisions/0325-every-value-for-a-debugger.md)): text as it is, in full; a list, map, set, record, union, tuple or optional as `print` writes it inside a list: `[3, 4, 5]`, `Item(name: "muffin", price: 2.5)`, `Circle(radius: 1.5)`, `none`. A type's own `Display` isn't run, and `secret` fields show as `<secret>`. So does every variable or parameter that holds a secret (8.7), a number too, and a list `map` makes from secrets: its value is never written beside it. A value changed in place without being stored again shows its old text until it is stored. It runs slower, and is meant for editors, not for shipping; `kavach.toml` has no setting for it.
- In VS Code, `F5` in a `.kav` file builds the program with `kavach build --debug` and starts the system's debugger on it, through the C/C++ extension or CodeLLDB; breakpoints go on Kavach lines ([the extension's guide](../../../editors/vscode/README.md#debug)). Kavach adds no debugger of its own.

```
$ kavach build --debug shop.kav -o .kavach/debug/shop
$ gdb -batch -ex 'break shop.kav:9' -ex run -ex 'info locals' .kavach/debug/shop
count = 12
p = 5
paid = true
total = 2.5
label = 0x7ffd5c2e1a40 "Anna: 12"
```
- A program built with Cranelift (one LLVM can't build yet, or `KAVACH_BACKEND=cranelift`, 10.11) gets a symbol file with symbol names but no lines yet.
- On Windows the program names its PDB by its full path, so a tool finds it wherever the program runs; on Linux a tool looks beside the program, so a program packed with `--compress`, which runs from the cache folder, needs the tool pointed at `game.debug` (gdb's `symbol-file`). A bundle (10.17) has the symbol file beside the program inside it.
- macOS: not written yet (it needs `dsymutil`'s `.dSYM` folder).
