# 10. Modules and Packages

How code is split into modules and packages, how a project is laid out and built, how it uses other packages, and how it is set up. Each section is a file of its own: new sections go at the end, with the next number.

| Section | File |
|---|---|
| 10.1 Modules | [01-modules.md](01-modules.md) |
| 10.2 use | [02-use.md](02-use.md) |
| 10.3 Project layout | [03-project-layout.md](03-project-layout.md) |
| 10.4 kavach.toml | [04-kavach-toml.md](04-kavach-toml.md) |
| 10.5 Command line | [05-command-line.md](05-command-line.md) |
| 10.6 Tests | [06-tests.md](06-tests.md) |
| 10.7 Interop | [07-interop.md](07-interop.md) |
| 10.8 Editions | [08-editions.md](08-editions.md) |
| 10.9 Running code quickly | [09-running-code-quickly.md](09-running-code-quickly.md) |
| 10.10 A library for other languages | [10-a-library-for-other-languages.md](10-a-library-for-other-languages.md) |
| 10.11 Settings reference | [11-settings-reference.md](11-settings-reference.md) |
| 10.12 Dependencies | [12-dependencies.md](12-dependencies.md) |
| 10.13 Environment variables and .env files | [13-environment-variables.md](13-environment-variables.md) |
| 10.14 Workspaces | [14-workspaces.md](14-workspaces.md) |
| 10.15 Tagged literals | [15-tagged-literals.md](15-tagged-literals.md) |
| 10.16 Embedded files | [16-embedded-files.md](16-embedded-files.md) |
| 10.17 Shipping an app | [17-shipping-an-app.md](17-shipping-an-app.md) |
| 10.18 Recording and replaying a run | [18-recording-and-replaying-a-run.md](18-recording-and-replaying-a-run.md) |
| 10.19 Boards and the `no_heap` profile | [19-boards.md](19-boards.md) |

## Open questions

- How to run one `test` block alone (10.9), for the editor's ▶ Run button above it: a flag such as `kavach test file --test "name"`, or `--fn` taking a block's name too.
- Registry name and URL (e.g. `hub.kavach.io`), version numbers and how they are chosen, and package signing.
- What a built program says about its build (10.5, chosen 2026-11-23, for a maintainer's review): the moment, the system and the options that change the program, with `SOURCE_DATE_EPOCH` for repeatable builds. Not yet: the commit of the program's own source, or a hash of its files.
- Watching the files a program reads (10.5, chosen 2026-12-01, for a maintainer's review; decision 0158). Not yet: a `[run] watch` setting for files read outside `std.fs` (through C, or by another program), and an event a program running hot could handle instead of running again.
- A tag's checker that reads a file (10.15, chosen 2026-12-08, for a maintainer's review; decision 0187). Not yet: more than one file, a folder, the file's path chosen by each program instead of by the tag, and keeping a checker's reading of the file between literals, so a large schema is parsed once, not once per literal.
- A tag checker's suggested fix (10.15, chosen 2026-12-08, for a maintainer's review): `LiteralProblem.fix` replaces the characters the problem marks, and counts as safe. Not yet: a fix the literal can't hold as written (a quote, a line break, or a backtick, `\` or `{` in a template, which could be escaped), more than one fix for a problem, and a fix outside the literal (a `use` to add).
- Braces as text under a tag without `param` (10.15, chosen 2026-12-09). For a maintainer's review: escapes are still read there. Not yet: when two tags of one name are in one program, one with `param` and one without (two packages' `sql`), the one without still reads `{…}` as a parameter and refuses it, as the compiler reads a template before it knows which tag a name means.
- Tagged literals that give their value (10.15, chosen 2026-12-02; decision 0163). Not yet: warnings from a checker that gives a value, a value that is a map, an optional, `Bytes` or `Decimal`, and native code making a module constant's value once at start instead of from constants at each read.
- Shipping an app (10.17, chosen 2026-12-01, for a maintainer's review; decision 0156). Not yet: signing and notarizing a macOS app, signing a Windows executable, an icon with several sizes, Linux packages (AppImage, Flatpak, `.deb`), an installer for Windows, `kavach build --target` to build for Linux on Windows or macOS (built on Linux or in a container for now, 2026-12-09), and Control Flow Guard (Windows) and CET shadow stacks (x86-64), each after a probe; the cheap exploit mitigations are on (decision 0194). Links and files an app opens (10.17, chosen 2026-12-08, for a maintainer's review): not yet on Windows, where an installer writes them in the registry; not yet on macOS, which gives the app the link or file as an event that Kavach doesn't read yet; and on Linux, a file type is always a new type of the app's own, so the app can't say it opens a kind of file the system already knows, such as `png` (a `mime` key in each file type, naming the system's type, would allow it).
- What allowing `unsafe` grants (10.12, chosen 2026-12-08 by a maintainer: every capability). For a maintainer's review: `can` is still checked on such a package's Kavach code, rather than dropped for it; and the words `kavach add` and `kavach audit` use, which name its unsafe code as well as its C.
- Running hot in native code (10.5, chosen 2026-12-09, for a maintainer's review; decision 0211): `kavach run --hot --native`, not `--hot` choosing native code by itself when a program calls C. Not yet: keeping the values when a body makes a kind of value the program didn't make before (native code would need to number kinds of values the same way in each version, and the runtime to take new ones while it runs); and crash reports naming the functions of code swapped in.
- Hot reload when a record's fields change (10.5, chosen 2026-12-09, for a maintainer's review; decision 0212): fields matched by name, a new field needs a default. Not yet: a union's variant fields, a changed field type, keeping the values in native code, and changing the values only lambdas made before the change, other tasks or a map's keys hold (an added field reads as its default there).
- C files in a package (10.7, decision 0182, Accepted). Not yet: prebuilt libraries a package carries for each system, include folders, flags for one file, C++ files, and `kavach run --native` compiling them.
- Recording and replaying a run (10.18, decision 0173, Accepted). Not yet: the answers of the network, of other programs (`std.process` output and exit codes), of AI models (`ask`) and of the console (`io.read_line`); time limits (`.timeout`, 9.6) and `select` waits; native code (`run --native` and built programs); keeping a replay from writing files; a durable agent's own journal during a replay; and the order of task turns, for programs whose tasks' order depends on time.
- Calling Kavach from other languages (10.10, decision 0221, Accepted 2026-12-10). Not yet: records of C types by value, as a C `struct` (they cross as JSON); a panic in a function that can't fail, or in a library built with Cranelift, caught instead of ending the process; and bindings for more languages.
- Boards and the `no_heap` profile (10.19, decision 0222, Accepted 2026-12-10). Not yet: interrupt handlers, and a safe way to share a value between a handler and `main`; tasks on a board, each with a stack of a size known when building; a heap on a board, given by the board package; records passed to C by value on 32-bit ARM and RISC-V; whether `Int` stays 64 bits on a 32-bit processor; the `no_heap` check on one function of a desktop program, such as an audio callback; writing a program to a real chip and debugging it there.
