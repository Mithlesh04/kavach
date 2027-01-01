# What Kavach 1.0 is, and what it isn't

This page says plainly what you can count on in Kavach 1.0, and what you can't.

## What 1.0 promises

Code that compiles with 1.0 keeps compiling, and does the same, as long as it uses only **stable** features. [Spec 10.8](../spec/10-modules-and-packages/08-editions.md) gives the promise in full: what a new edition may change, what a minor version may add, and what was never promised.

## What may still change

Every feature in spec 12.8's list is **experimental**: it works and is tested, but a minor version such as 1.1 may change it. The list is long on purpose, because many parts are new and few people have used them. The biggest entries:

- agents, `ask<T>` and everything AI;
- everything on the GPU;
- windows, sound, pictures, fonts, video and apps;
- `std.tensor` and `std.table`;
- `std.http` beyond a plain client and server, HTTP/2, HTTP/3 and gRPC;
- plugins, boards, and libraries for other languages.

The core language, errors, contracts, testing, collections, text, JSON, files, time and the command line are stable, except for the parts the list names.

## Where it runs

| System | State |
|---|---|
| Windows, x86-64 | Ready-built, tested |
| Linux, x86-64 | Ready-built, tested. The archive is built on Ubuntu 22.04 |
| macOS | No ready-built release, and nothing is tested there. It may build [from source](../../README.md#macos) |
| ARM64 (Windows, Linux) | No release |
| Android, iOS, WebAssembly | Not supported. The [playground](https://kavachlang.com/playground/) runs Kavach in the browser through the interpreter |

`kavach build` needs a linker from the system: a C compiler on Linux, the Visual Studio Build Tools on Windows. `kavach run` needs neither.

A Kavach you build from source also needs LLVM's tools: `rustup component add llvm-tools`. Without them `kavach build` still works, but makes slower programs through its other backend, Cranelift, and doesn't say so. The ready-built releases hold the tools.

## What isn't there

- **No outside security audit.** The memory safety, the sandbox for plugins and the limits of agents are tested and fuzzed by the project itself, not checked by an independent firm. Don't make Kavach the only guard of something valuable.
- **No package registry.** A package depends on others by folder or by git address ([spec 10.12](../spec/10-modules-and-packages/12-dependencies.md)).
- **No production users that we know of.**
- **The speed targets aren't reached yet.** [Decision 0017](../decisions/0017-native-platform-and-speed-targets.md) sets them, and the [benchmarks](../../benchmarks/README.md) show what is measured. Some of their numbers are old or still to be measured. Measure your own program before you choose Kavach for its speed.
- **Loops that read `Bytes` one at a time and also call other functions** are slower in built programs than they could be. A fault that gave wrong results was fixed the safe way just before 1.0. Making these loops fast again is planned for a later 1.0 version.
- **An agent that sends an event to an agent with no journal** (`journal: false`). When the program stops before the sender's handler ends, such a send can't be found again: one that had ended stops the sender's event with a message, and one that the stop cut off is made again. Give both agents a journal, the default in a project ([spec 8.5](../spec/08-capabilities-and-agents/05-agent-modes.md#durable-handlers)).
- **Workers with time limits in a durable agent.** When tasks of a handler share work through a channel and also use time limits, and the program stops in the middle, a limit's result can be read at another piece of work after the restart. Sometimes the event also stops with a message instead of going on, as Kavach can't tell that a worker got another piece from changed arguments. No call is doubled or mixed up by either ([spec 8.5](../spec/08-capabilities-and-agents/05-agent-modes.md)).
- **Ranges of numbers wider than 64 bits kept in a value** (a variable, a field, a parameter of type `Range<Int<bits: 128>>`) run with `kavach run`, but `kavach build` refuses them with a message.
- **A command the spec describes but that isn't built:** `kavach repl`. Unchanged code is built and tested again each time. The spec marks such parts *not built yet*.

What comes next is in the [roadmap](roadmap.md).

## How Kavach changes after 1.0

| Version | May hold |
|---|---|
| 1.0.1 | Fixes only |
| 1.0.2 | Fixes, and the finished work that missed 1.0: a project's own layout, the calls that led to a panic in native code, `catch` chains and your own `Channel` and `Shared` |
| 1.0.3 | Fixes, most of them for speed |
| 1.0.4 | Fixes: speed, the order of `drop`, small faults |
| 1.1.0 | Controls for running agents, debugging in VS Code, `inout self`, `Tasks`, tags, a much faster `kavach run` |
| 1.2.0 | Fixes, the pipe `\|>`, clearer errors for forms of other languages, `kavach fix --option`, `rename`, `edit` and `api check`, several patterns in a `match` arm, dates with an order, a failed contract's values, shapes in tensor types, and fewer copies |
| 1.3.0 | Commands that find, read and change code by name, for people and AI assistants: `read`, `find`, `callers`, `edit` by place, `move`, `delete`, `do`, and short answers; every command starts faster |
| Each 1.x after it | New features, changes to experimental ones, and features that become stable |
| A new edition | Changes that break old code. A package stays on its edition until you move it |

The release notes of each version list every change to an experimental feature, with the code before and after.

## When something is wrong

- **A security problem:** report it in private, as [SECURITY.md](../../SECURITY.md) says.
- **A bug:** [open an issue](https://github.com/Mithlesh04/kavach/issues/new/choose) with a small program that shows it and what `kavach --version` prints.
- **Code that compiled with an older 1.x and doesn't now:** that is a bug, unless the release notes name it. Please report it.
