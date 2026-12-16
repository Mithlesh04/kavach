# 8.10 Plugins: code loaded while running

Accepted by a maintainer (2026-12-09): Kavach source run by the interpreter, a plain `pub fn` for each method, the name `std.plugin`, one sandboxed process for each plugin loaded, from the start, run by a small host program shipped beside the game, and plugins reading nothing from disk: the game passes in what they need through its calls. The defaults and the rest were accepted by a maintainer as recommended (2026-12-10): the default budgets stay, and the host program is given read access to itself through `icacls` when a plugin is first loaded. The choices are in [decision 0219](../../decisions/0219-safe-mod-scripts.md). **Built** on Linux and Windows (2026-12-09); macOS later.

A **plugin** is Kavach source that a program loads while it runs: a game's mods, a creator's job script, a service's extension. The program decides what a plugin may touch. A plugin that asks for more is refused before any of it runs, and each plugin runs in a process of its own that the system keeps from files, the network and other programs.

`std.plugin` has one function, `plugin.load<T>`. `T` is an interface (2.8) the program declares: the functions it will call. The other arguments are the plugin's name for messages, its source text, and an implementation for each capability the program grants, named by its capability as `start` takes them (8.8):

```kavach
// The game: what a job script may do, and what the game calls.
use std.fs
use std.plugin

type Spot {
    x: Int
    y: Int
}

type Target = Safe | Cash | Gold

type Layout {
    name: String
    minutes: Int
}
type JobError = NoRoom | Denied(reason: String)

capability Jobs {
    fn place_target(at: Spot, kind: Target) ! JobError
    fn add_stash(at: Spot) ! JobError
}

interface JobScript {
    fn on_start(self, seed: Int) -> Layout ! JobError
    fn on_alarm(self, guards: Int) -> Int ! JobError
}

type GameJobs: Jobs {
    world: Shared<World>

    fn place_target(self, at: Spot, kind: Target) ! JobError { … }   // the game's own rules
    fn add_stash(self, at: Spot) ! JobError { … }
}

fn load_job(path: String, world: Shared<World>) -> JobScript ! Error uses Fs.read("mods"), Jobs {
    const source = try fs.read_text(path)
    try plugin.load<JobScript>(path, source, Jobs: GameJobs(world: world), steps: 200_000)
}

fn start_job(script: JobScript) -> Layout ! JobError {
    try script.on_start(42)               // runs the plugin's `on_start`
}
```

The plugin is a plain `.kav` file. It has a `pub fn` for each method of `T`, with the method's name, its parameters without `self`, and its result and error. It sees the program's types through the module `host`:

```kavach
// mods/vault-run.kav
use host.{Jobs, JobError, Layout, Spot, Target}

pub fn on_start(seed: Int) -> Layout ! JobError uses Jobs {
    try Jobs.place_target(Spot(x: 10, y: 4), Target.Safe)
    try Jobs.add_stash(Spot(x: 2, y: seed % 8))
    Layout(name: "Vault run", minutes: 8)
}

pub fn on_alarm(guards: Int) -> Int ! JobError {
    guards + 2
}
```

Rules:

1. **`T` is an interface of the program whose every method can be refused:** its error is a union with the variant `Denied(reason: String)`, written in it (a capability's error has it without, 8.2). Anything else is a compile error at `plugin.load<T>`. Its methods have no `inout` parameters, and `T` isn't generic (not built yet).
2. **Only plain data crosses.** The parameters and results of `T`'s methods and of every granted capability's methods are copied between the program and the plugin as JSON (2.12), so they hold only numbers, `Bool`, `String`, `Bytes`, lists, dicts, sets, optionals, tuples, and records and unions made of these. A float's `NaN` and infinities arrive as `none`, as JSON writes them.
3. **Only the program's own capabilities can be granted:** those declared with `capability` (8.2), each with its implementation. A built-in capability (`Fs`, `Net`, `Console`, …) can't be: declare a capability whose implementation does what the plugin may. So everything a plugin can do to the outside world goes through code the program wrote. As naming a function value does (8.1), `plugin.load` uses what it grants: `load_job` above writes `uses Jobs`.
4. **A plugin has no default capabilities** (8.1, rule 7): its functions may use only what `plugin.load` grants, written in their `uses`.
5. **A plugin may use the pure parts of `std`:** `std.math`, `std.text`, `std.collections`, `std.json`, `std.regex`, `std.vec`, `std.base64` and `std.random` (whose keys need nothing, 14.15, *Keys*), and the prelude. Not: other `std` modules (so not the clock or the machine), `unsafe`, `extern`, `agent`, `spawn`, `parallel_map`, `gpu` code and embedded files (10.16). Each is an error when it is loaded. So a call's result depends only on its arguments and on what the program's capabilities answer, and it is the same on every machine.
6. **The plugin is checked when it is loaded,** as `kavach check` checks a file, with `host` and the allowed parts of `std` as the only modules it can `use`. Any error, a missing function for one of `T`'s methods, or one whose signature differs, fails `plugin.load` with `PluginError.Rejected(errors)`, each error a line: `greedy.kav:2: …`. Nothing of the plugin has run.
7. **Each call has a budget of `steps`** (each call of a function and each turn of a loop is one; default 1,000,000), counted by rule, so a plugin runs out at the same step on every machine. **`memory`** (default 64 MB) is the most the plugin's process may hold, kept by the system (below); a count of the bytes a call's values hold, the same on every machine, is not built yet.
8. **A call that can't finish fails, and the program goes on.** A call that runs past its steps or memory, nests its calls deeper than the interpreter allows, or panics, fails with `Denied(reason)`, the reason starting with the plugin's name: `forever.kav: it ran out of steps: 100000`. The panic's message is printed. A call whose process crashed, broke a rule of its sandbox, or took longer than 10 seconds (below) fails the same way. The plugin can be called again: after its process ended, the next call starts a new one.
9. **A plugin keeps no state between calls,** and reads nothing from disk. Its module constants are worked out when it is loaded (1.13), and can't hold state that changes. What it needs is passed in through its calls, and given back as their results, as `on_alarm`'s `guards` is.
10. **`plugin.load<T>` is written on one line,** from `plugin` to the `>`, as above: the compiler makes it into a call of code written for it, which takes the same place in the line. The arguments after it may go on lines of their own, as any call's may.

### The plugin's process

Each `plugin.load` starts one process for that plugin: `kavach-plugin-host`, a small program with the interpreter in it, which `kavach build` puts beside the program (and `kavach run` finds beside `kavach`). It locks itself into the sandbox before it reads the plugin's source, so the source is checked and run inside it. It can't open a file, a network connection or another program:

| System | How the host is kept in |
|---|---|
| Linux | Resource limits (address space, files, no new processes), `no_new_privs`, Landlock refusing every file where the kernel has it, and a seccomp filter that allows only the calls the interpreter makes on its pipes, refuses those that only look (opening a file) and ends the process at any other: a socket, a new process, code made while running, a signal to another process |
| Windows | The game starts it in an AppContainer with no capabilities (no network, no user files), with no console, `win32k` calls off, no code made while running and no child processes, in a job object: one process, a memory limit, one core's share, no clipboard or desktop. It refuses to run a plugin outside an AppContainer. The container is given read and run access to the host program alone |
| macOS (later) | A sandbox profile that denies everything but its pipes, and resource limits |

- **Calls cross by the host's standard input and output,** a line of JSON each way (rule 2). When the plugin calls a granted capability, the line comes back to the program, which runs its implementation with its own rights while the call waits, and sends the answer back.
- **Budgets are kept twice.** Steps are counted in the host, the same on every machine (rule 7). The system limits the host's memory (the `memory` budget and 512 MB for the interpreter), and the program ends a call that takes longer than 10 seconds. These limits of the system may not stop a call at the same point on every machine.
- **A call costs more than a function call:** a round trip on a pipe, tens of microseconds, and one more for each capability call the plugin makes. Starting a plugin takes milliseconds. Give capabilities that take lists (`place_targets([…])`) where a plugin would call them many times.
- **Where the host can't be sandboxed** (macOS for now, the browser playground, consoles, iOS), or isn't beside the program, `plugin.load` fails with `Rejected`, saying why.

What a plugin that oversteps gets:

```kavach
// mods/greedy.kav
use std.fs
use host.{Jobs, JobError, Layout}

pub fn on_start(seed: Int) -> Layout ! JobError uses Jobs {
    const save = fs.read_text("../saves/slot1.json") catch ""   // reads the player's files
    Layout(name: save, minutes: 1)
}
```

```kavach
const s = try plugin.load<JobScript>("greedy.kav", source, Jobs: jobs)
// fails with PluginError.Rejected, whose errors are:
//   greedy.kav:2: `std.fs` can't be used by a plugin
//   greedy.kav:6: `fs.read_text` needs `Fs`, which this plugin isn't given
//   greedy.kav: `on_alarm` is missing: the game's interface has it
```

```kavach
// mods/forever.kav: loads, then runs out of steps (its `use` line and `on_alarm` left out)
pub fn on_start(seed: Int) -> Layout ! JobError {
    let n = 0
    while n >= 0 { n = n + 1 }
    Layout(name: "never", minutes: 0)
}
```

```kavach
const layout = script.on_start(42) catch e => match e {
    JobError.Denied(reason) => fallback_layout(),   // "forever.kav: it ran out of steps: 200000"
    JobError.NoRoom => fallback_layout(),
}
```

A plugin's capability calls can be refused too, by the program's implementation: `GameJobs.place_target` can fail with `NoRoom` or `Denied` when a job has too many targets, and the plugin handles it or passes it on.

**Loading again.** A plugin keeps no state, so loading its new source and using the new value loses nothing. A program that wants new versions while it runs watches its plugins' folder with `fs.watch` (14.3), which `kavach run --hot` leaves to the program (10.5), and loads the changed file again.

**The same on every machine.** The interpreter gives the same bits as native code (decision [0122](../../decisions/0122-floats-give-the-same-bits-everywhere.md)), and rule 5 keeps out every read that differs between machines. Programs that run a simulation together (lockstep, replays) load the same source with the same budgets, and can compare its hash first (`crypto.sha256`, 14.19).

**Generated plans** (8.9) use the same loading: a plan is a plugin with one function, run under an agent's limits.
