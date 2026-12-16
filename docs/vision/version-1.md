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
- **Loops that read `Bytes` one at a time and also call other functions** are slower in built programs than they could be. A fault that gave wrong results was fixed the safe way just before 1.0. Making these loops fast again is planned for 1.0.1.
- **An agent's calls made at the same time.** When a handler makes capability calls in tasks (`spawn`) and the program stops before the event ends, the event doesn't go on at the next start: Kavach sets it aside and says so, as it can't be sure which call got which answer. Such calls can also have the same `agents.call_key()`, and so can a call made inside another call's implementation: a service that drops repeated keys could drop a real call. Make such calls one after another ([spec 8.5](../spec/08-capabilities-and-agents/05-agent-modes.md)). Planned for 1.0.1.
- **Starting the same agent twice in one program.** Call an agent's `start()` once, and pass the running agent to the functions that need it. Two running copies of one agent count their limits apart, so together they can pass a limit such as `sum(amount) <= 100 per day`. And a second `start()` while an event is under way can run that event again, so a payment could be made twice. Planned for 1.0.1.
- **An agent that sends an event to another agent.** When a handler itself sends an event to another agent that goes on after a restart, and the program stops before the handler ends, the event can be sent again at the next start: a payment made there could be made twice. Send it inside a capability's implementation, whose outcome is kept, or make the payment in the first agent. Planned for 1.0.1.
- **Ranges of numbers wider than 64 bits kept in a value** (a variable, a field, a parameter of type `Range<Int<bits: 128>>`) run with `kavach run`, but `kavach build` refuses them with a message.
- **Commands the spec describes but that aren't built:** `kavach api check`, `repl`, `edit`, `rename` and `audit --panics`. The `[architecture]` rules of `kavach.toml` are read but not checked, and unchanged code is built and tested again each time. The spec marks such parts *not built yet*.

What comes next is in the [roadmap](roadmap.md).

## How Kavach changes after 1.0

| Version | May hold |
|---|---|
| 1.0.1 | Fixes only |
| 1.1 | New features, changes to experimental ones, and features that become stable |
| A new edition | Changes that break old code. A package stays on its edition until you move it |

The release notes of each version list every change to an experimental feature, with the code before and after.

## When something is wrong

- **A security problem:** report it in private, as [SECURITY.md](../../SECURITY.md) says.
- **A bug:** [open an issue](https://github.com/Mithlesh04/kavach/issues/new/choose) with a small program that shows it and what `kavach --version` prints.
- **Code that compiled with an older 1.x and doesn't now:** that is a bug, unless the release notes name it. Please report it.
