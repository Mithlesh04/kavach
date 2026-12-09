# 0219. Safe mod scripts: Kavach source in a sandboxed process of its own

- **Status:** Accepted by a maintainer (2026-12-09): option A, plain `pub fn`s, the name `std.plugin`, an OS sandbox from the start, one sandboxed process for each plugin loaded, a small host program shipped beside the game (on Windows with `win32k` off too), and plugins reading nothing from disk. The defaults (budgets, the memory margin, the watchdog's time) and the older open questions keep the recommendations below, accepted by a maintainer (2026-12-10): the default budgets stay, and the host program gets read access to itself through `icacls` at the first load.
- **Built** on Linux and Windows (2026-12-09): `std.plugin`, the host program, the protocol, steps, and both sandboxes; macOS later. On Windows the host is started with no console (`DETACHED_PROCESS`: a console host can't start in an AppContainer), links no `user32` (`/OPT:REF`, and `kavach-runtime-process` without `kavach-runtime-core`'s devices), and is given read and run access to itself through `icacls`. Built alone (`cargo build -p kavach-plugin-host`) it leaves out the interpreter's system parts; built with `kavach-cli` in one command, Cargo joins their features and it links `user32`, which the AppContainer then can't load. Not built yet: a count of each call's bytes that is the same on every machine (the system's memory limit stands in), `inout` parameters and generic interfaces.
- **Date:** 2026-12-09
- **Changes:** spec [8.10](../spec/08-capabilities-and-agents/10-plugins.md) (new); the `std.plugin` row in spec [14.1](../spec/14-standard-library/01-organization.md); `stdlib/plugin/plugin.kav`; `compiler/driver/src/plugins/` (the code each `plugin.load` becomes, and what the host checks); `compiler/interp/src/plugin_child.rs`; the host program `runtime/plugin`; `runtime/process/src/plugins.rs`, `sandbox.rs` and `sandbox_linux.rs`, the new system calls, and a line for them in AGENTS.md section 8

## Context

Games let players and creators add content. Some of it is code: a job layout that places targets when the alarm goes off, a rule for a custom race. Today a mod is usually Lua, C# or a native library, and a bad mod can read the player's files, open network connections, hang a frame or crash the game. Kavach's platform page promises better: "Mods are Kavach code limited by capabilities" ([platform.md](../vision/platform.md#games)), and plugins for services are "loaded as sandboxed Kavach code" there too.

The first user is VAULTFALL, on the Swarm engine. Its plan (Swarm 1.0, Phase 4) asks for "sandboxed creator scripts, limited by capabilities": job layouts may use small scripts, and a creator may change targets, stashes and routes, never physics, police strength or scores. What the game's design adds:

- **Native code.** The game calls C (Jolt), so it runs only as native code (`kavach build`, `kavach run --native`). Mods must run beside a native program.
- **Same results everywhere.** Co-op and leaderboard replays need the simulation to give the same bits on every machine (decision [0122](0122-floats-give-the-same-bits-everywhere.md)). A mod that runs during a job must do the same, and fail the same way on every machine.
- **Reviewed by a person.** Every creator item gets a person's review and a "creator-safe" tag, so a mod should be readable.
- **The frame budget.** A mod must not hang the game.

What exists already:

- Capabilities (8.1, 8.2): code names what it touches, and the compiler checks it. A game can declare its own capability (`capability Jobs { … }`) and give its implementation.
- Agents (8.3, 8.8): a `can` list narrows what code may use, checked at compile time; `start` takes an implementation for each declared capability.
- Generated plans (8.9, Phase 4): `Plan.compile(source, grant: [...])` already promises Kavach source compiled while running, rejected when it uses something outside its grant.
- The interpreter (decision [0014](0014-development-interpreter.md)): it runs the whole language with the same results as native code, checked by the conformance suite. It already runs outside the command line: the browser playground builds it for `wasm32-wasip1` (decision [0078](0078-browser-playground.md)).
- Interface values (2.15, decision [0029](0029-interface-values.md)).
- No state shared through modules: a module constant can't hold a `Shared`, a task or a channel (1.13), so a file of functions keeps no state between calls.
- Process trees (decision [0105](0105-std-process.md)): `runtime/process` starts programs in a Windows job object that ends them together, with its own `unsafe` system calls, `windows-sys` on Windows and `libc` on Unix.

## Options

### A. Kavach source, checked when loaded, run in the interpreter (chosen)

`plugin.load<T>(name, source, …)` checks the mod's source with only what the game grants, and gives a `T`, an interface the game declares. Each call of one of `T`'s methods runs the mod's function of that name in the interpreter.

- **Safety.** The checker: every effect needs a capability, and a mod gets only the game's own declared capabilities. `unsafe`, `extern`, `Foreign`, agents, tasks and the reads that differ between machines are load errors. The interpreter is safe Rust. Budgets of steps and bytes per call. And, by the maintainer's answer, the OS sandbox below, so a bug in the checker or the interpreter is not a hole.
- **Hot reload.** A mod keeps no state between calls (1.13), so loading it again loses nothing.
- **Determinism.** The interpreter gives the same bits as native code (0122). Steps and bytes are counted by rule, so a mod runs out at the same step on every machine.
- **Performance.** A tree-walking interpreter, plus a pipe between processes (below): fine for scripts that run on events, not for work per entity per frame.
- **Cost.** A new crate, `runtime/plugin`, linking the front end and the interpreter into programs that use `std.plugin` (decision [0024](0024-pay-only-for-what-you-use.md)); the sandbox's system calls; the glue that copies plain data.

### B. Kavach compiled to WebAssembly, run in an embedded WASM engine

Mods built into `.wasm` with the Kavach toolchain and run in `wasmtime` or `wasmi`. WASM isolates memory and meters fuel. But Kavach has no WASM backend for programs yet (decision [0005](0005-backends-cranelift-llvm-wasm.md), Phase 4); the engine is a large new dependency; NaN bits differ unless made canonical; `wasmtime`'s compiler makes code while running, which consoles and iOS forbid; and mods are binary files a person can't review. Not chosen.

### C. Native libraries, through `extern c library` (rejected)

No isolation: machine code can do anything the game can, and loading it needs `unsafe` (10.7). It is the risk this feature removes.

### D. A small script language of its own (rejected)

A second language to specify, check, teach and give tools to, and creators hit its walls at once. Option A with no grants is already pure Kavach functions.

## Decision

### The language side

- **`plugin.load<T>(name, source, <Capability>: implementation, …, steps:, memory:)`** in `std.plugin` (accepted). `T` is an interface the game declares; the capability arguments are written as `start`'s are (8.8). It gives a `T`, or fails with `PluginError.Rejected(errors)` listing the checker's errors.
- **The mod is a plain `.kav` file with a `pub fn` for each method of `T`** (accepted): the same name, the parameters without `self`, the same result and error. It sees the game's types through `use host.{…}`.
- **Grants are only the game's own declared capabilities** (8.2), never built-in ones. The mod may use the pure parts of `std`; not `unsafe`, `extern`, `Foreign`, `agent`, `ask`, tasks, embedded files, or reading the time or the machine.
- **Every method of `T` can be refused:** its error is a union with `Denied(reason: String)`, as a capability method's is (8.2).
- **Plain data crosses:** numbers, `Bool`, text, `Bytes`, lists, dicts, sets, optionals, tuples, and records and unions of them. Anything else in the signatures is a compile error at `plugin.load<T>`.
- **Budgets per call, counted by rule:** `steps` and `memory`, with defaults.

### The process: an OS sandbox from the start (accepted)

- **One child process per `plugin.load`** (accepted): `kavach-plugin-host`, a small program with the front end and the interpreter, built without the system's parts, which `kavach build` puts beside the game (accepted). It loads none of the game's libraries, so on Windows it can turn `win32k` calls off too.
- **Plugins read nothing from disk** (accepted): the game reads their source and passes it in, and passes what they need through its calls.
- **`plugin.load<T>` becomes Kavach code before checking:** a type that implements `T` by sending each call to the process, and a function that answers the plugin's capability calls with the game's implementations, written in the call's file with a name that fills the call's place in its line. So the interpreter and both backends run it with nothing of their own; only five runtime functions are new (`process.plugin_*_id`).
- **The source is checked in the child,** after it is locked down, so the checker never reads a stranger's text with the game's rights. The game gets the errors back.
- **Calls cross by the child's standard input and output,** as messages of plain data. A call of a method of `T` is one message there and one back. A capability call the mod makes is a message to the game, which runs its implementation on the thread that is waiting for the call, with the game's rights, and sends the answer back. Standard error carries a panic's message, which the game prints.
- **Budgets twice.** Steps and memory are counted by rule in the child, the same on every machine. The OS limits the child too, in case that counting has a bug: memory (the `memory` budget plus a fixed margin for the interpreter), one core, no child processes, and a watchdog in the game that ends a call taking more than a fixed wall time. An OS limit can differ between machines, so it is only the backstop.
- **A child that crashes, is killed or breaks a rule of the sandbox fails the call with `Denied(reason)`**, and the game goes on. The next call starts a new child, which loads the same source again: a mod keeps no state, so nothing is lost.

| System | Mechanism | What it needs |
|---|---|---|
| Windows (first) | The child starts in an **AppContainer** with no capabilities (no network, no user files, no other app's objects), suspended, put in a **job object**, then resumed. The job: one active process (no children), a process memory limit, a hard cap of one core's CPU rate, UI limits (no clipboard, no desktop, no global atoms), killed when the game's handle closes, killed on an unhandled exception. A mitigation policy forbids code made while running. | `CreateProcessW` with an attribute list (`InitializeProcThreadAttributeList`, `UpdateProcThreadAttribute`, `PROC_THREAD_ATTRIBUTE_SECURITY_CAPABILITIES` and `…_MITIGATION_POLICY`), `CreateAppContainerProfile` or `DeriveAppContainerSidFromAppContainerName`, `FreeSid`, and more limits through `SetInformationJobObject`. New `unsafe` calls in `runtime/process`, each with a `SAFETY:` comment. No new crate: two more `windows-sys` features (`Win32_Security_Isolation`, `Win32_System_Pipes`) |
| Linux (first) | The child is started with `std::process::Command` (no `unsafe` there). Before reading anything, it sets **rlimits** (address space, open files, file size 0, processes 0, core 0), sets `no_new_privs`, applies a **Landlock** rule set that allows no file access where the kernel has it (5.13+), and last a **seccomp-bpf** filter, on every thread, that allows only what the interpreter needs on its pipes (`read`, `write`, memory without `PROT_EXEC`, `futex`, signals to itself, the clock, `getrandom`, `exit`), refuses with `EPERM` the calls that only look (opening or reading a file's details), and kills the process on any other call. Namespaces were left out: many systems refuse them (Ubuntu 24.04), and seccomp is the wall that is always there. | `setrlimit`, `prctl`, `getpid`, `seccomp` (by `syscall`), the two `landlock_*` system calls (by `syscall`). New `unsafe` calls in `runtime/process`, each with a `SAFETY:` comment. No new crate: `libc` has the numbers and structures; the BPF filter is a short table written by hand, not `seccompiler` |
| macOS (later) | `sandbox_init` with a profile that denies everything but the pipes and memory, plus rlimits as on Linux. | `sandbox_init`, an `extern "C"` function of the system's `libsandbox`, deprecated by Apple but used by browsers: new `unsafe`. No new crate |

Systems with no child processes (the browser playground, consoles, iOS) have no `std.plugin`: `plugin.load` fails with `Rejected`, saying the system can't sandbox it.

**Built:** Linux and Windows (2026-12-09); macOS after them.

### Costs, to measure before building

| Cost | Estimate |
|---|---|
| Starting a child and checking a small mod | Linux about 5 ms; Windows about 30 to 100 ms (the first AppContainer profile is slower) |
| One call with small arguments (one round trip on a pipe) | Linux about 10 to 20 µs; Windows about 20 to 50 µs |
| Each capability call the mod makes | One more round trip |
| Memory per child | The executable's pages are shared; a few MB of its own, plus what the mod's values hold |

So a mod that makes 100 capability calls in one event costs a few ms on Windows. A game's capabilities should take lists (`place_targets([…])`) where a mod would call them many times.

## Consequences

- A game can take mods from strangers: what a mod may touch is the game's list, read from the `plugin.load` call. A mod that asks for more is refused before it runs; one that finds a hole in the checker or the interpreter is still inside a process that can't open a file, a socket or a program.
- Mods are source, so a person can review them, and every machine can compare their hashes before a co-op job.
- Each call costs a pipe's round trip on top of the interpreter. Scripts that run on events are fine; per-entity work each frame stays in the game.
- `runtime/process` gets new `unsafe` system calls; AGENTS.md section 8 names them when this record is accepted.
- The host program must be readable from an AppContainer on Windows. Under `Program Files` it is; a game folder elsewhere (a Steam library on another drive) needs read access granted to the container.
- The interpreter in the child must stay on one thread, and need no system call outside the seccomp list. Hostile tests (mods that try every forbidden thing, and a child that tries each blocked system call) go with the build.

## Alternatives considered

The options above. Also:

- **The interpreter inside the game's own process, with the OS sandbox later:** the first draft of this record. Cheaper calls, but a bug in the checker or the interpreter would be a hole. The maintainer chose the sandbox from the start.
- **The game's own executable as the host,** started again in a mode of its own: nothing extra to ship, but it loads the game's libraries (`user32`, the GPU, Jolt), so `win32k` calls can't be turned off, and it links everything the game does. A maintainer chose the small host program (2026-12-09).
- **`seccompiler` and `landlock` crates** for Linux: tidier code, but new dependencies, each needing its own record. The system calls are few enough to write with `libc`.
- **Mods under an agent's `limit`s** (8.3): limit windows are measured in wall time, which differs between machines and breaks lockstep. The game counts in its capability's implementation instead.
- **Granting built-in capabilities** (`Fs.read("mods/heist")`): then the game's grant must be read together with Kavach's narrowing rules to know what a mod can do, and the sandbox would have to open holes for it.
