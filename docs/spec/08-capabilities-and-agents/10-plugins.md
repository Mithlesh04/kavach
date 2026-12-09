# 8.10 Plugins: code loaded while running

**(Not built yet.** Accepted by a maintainer (2026-12-09): Kavach source run by the interpreter, a plain `pub fn` for each method, the name `std.plugin`, and each plugin in a sandboxed process of its own from the start. The rest is for a maintainer's review. The choices are in [decision 0219](../../decisions/0219-safe-mod-scripts.md).)

A **plugin** is Kavach source that a program loads while it runs: a game's mods, a creator's job script, a service's extension. The program decides what a plugin may touch. A plugin that asks for more is refused before any of it runs, and each plugin runs in a process of its own that the system keeps from files, the network and other programs.

`std.plugin` has one function, `plugin.load<T>`. `T` is an interface (2.8) the program declares: the functions it will call. The other arguments are the plugin's name for messages, its source text, and an implementation for each capability the program grants, named by its capability as `start` takes them (8.8):

```kavach
// The game: what a job script may do, and what the game calls.
use std.fs
use std.plugin

type Spot { x: Int, y: Int }
type Target = Safe | Cash | Gold
type Layout { name: String, minutes: Int }
type JobError = NoRoom | Denied(reason: String)

capability Jobs {
    fn place_target(at: Spot, kind: Target) ! JobError
    fn add_stash(at: Spot) ! JobError
}

interface JobScript {
    fn on_start(self, seed: Int) -> Layout ! JobError
    fn on_alarm(self, inout guards: Int) ! JobError
}

type GameJobs: Jobs {
    world: Shared<World>

    fn place_target(self, at: Spot, kind: Target) ! JobError { … }   // the game's own rules
    fn add_stash(self, at: Spot) ! JobError { … }
}

fn load_job(path: String, world: Shared<World>) -> JobScript ! Error uses Fs.read("mods") {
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

pub fn on_alarm(inout guards: Int) ! JobError {
    guards = guards + 2
}
```

Rules:

1. **`T` is an interface whose every method can be refused:** its error is a union with the variant `Denied(reason: String)`, as a capability method's is (8.2). Anything else is a compile error at `plugin.load<T>`.
2. **Only plain data crosses.** The parameters and results of `T`'s methods and of every granted capability's methods are copied between the program and the plugin, so they hold only numbers, `Bool`, `String`, `Bytes`, lists, dicts, sets, optionals, tuples, and records and unions made of these. A function, an interface value, a `Shared`, a task, a channel, a handle (a window, a texture) or a type with `Drop` there is a compile error at `plugin.load<T>`, naming the type and the field.
3. **Only the program's own capabilities can be granted:** those declared with `capability` (8.2), each with its implementation. A built-in capability (`Fs`, `Net`, `Console`, …) can't be: the error says to declare a capability whose implementation does what the plugin may. So everything a plugin can do to the outside world goes through code the program wrote. Like naming a function value (8.1), `plugin.load` needs what the implementations' methods use.
4. **A plugin has no default capabilities** (8.1, rule 7): its functions may use only what `plugin.load` grants, written in their `uses`.
5. **A plugin may use the pure parts of `std`:** `std.math`, `std.text`, `std.collections`, `std.json`, `std.regex`, `std.vec`, `std.base64` and `std.random`'s keys (14.15, *Keys*), and the prelude. Not: other `std` modules, `unsafe`, `extern`, `Foreign`, `agent`, `ask`, `spawn` and every other task or channel, embedded files (10.16), tagged literals that read files (10.15), and reading the time or the machine. Each is an error when it is loaded. So a call's result depends only on its arguments and on what the program's capabilities answer, and it is the same on every machine.
6. **The plugin is checked when it is loaded,** as `kavach check` checks a file, with `host` and the allowed parts of `std` as the only modules it can `use`. Any error, a missing function for one of `T`'s methods, or one whose signature differs, fails `plugin.load` with `PluginError.Rejected(errors)`, each error a line as `kavach check` prints it. Nothing of the plugin has run.
7. **Each call has a budget:** `steps` (each call of a function and each turn of a loop is one step; default 1,000,000) and `memory` (the bytes the call's values hold; default 64 MB). Both are counted by rule, not measured, so a plugin runs out at the same step on every machine.
8. **A call that can't finish fails, and the program goes on.** A call that runs past its steps or memory, nests its calls deeper than the interpreter allows, or panics, fails with `Denied(reason)`, and its changes to `inout` arguments are dropped. The panic's message is printed, as an agent handler's is (8.8). A call whose process crashed, broke a rule of its sandbox, or was stopped by a limit of the system (below) fails the same way. The plugin can be called again: after its process ended, the next call starts a new one.
9. **A plugin keeps no state between calls.** Its module constants are worked out when it is loaded (1.13), and can't hold state that changes. State it needs is passed in and given back, as `on_alarm`'s `inout guards` is.
10. **It runs in a sandboxed process of its own,** in the interpreter, beside native programs too (below). The program pays for it only when it uses `std.plugin` ([decision 0024](../../decisions/0024-pay-only-for-what-you-use.md)).

### The plugin's process

Each `plugin.load` starts a child process: the program's own executable, started again as a plugin host, with the interpreter built in. The system locks the child down before it reads the plugin's source, so the source is checked and run inside the sandbox. The child can't open a file, a network connection or another program, on any system that has `std.plugin`:

| System | How the child is kept in |
|---|---|
| Windows | An AppContainer with no capabilities, and a job object: no child processes, a memory limit, one core, no clipboard or desktop, no code made while running |
| Linux | Resource limits, Landlock where the kernel has it, new namespaces where the system allows them, and a seccomp filter that ends the child at any system call outside the few the interpreter needs |
| macOS (later) | A sandbox profile that denies everything but its pipes, and resource limits |

- **Calls cross by a pipe,** as plain data (rule 2). A call of a method of `T` is a message to the child and one back. When the plugin calls a granted capability, the message comes back to the program, which runs its implementation with its own rights, while the call waits, and sends the answer to the child.
- **Budgets are kept twice.** Steps and memory are counted in the child, the same on every machine (rule 7). The system limits the child's memory (the `memory` budget and a fixed margin for the interpreter) and its cores, and the program ends a call that runs longer than a fixed time. These limits of the system are a backstop: a call they stop fails with `Denied` as in rule 8, but unlike the steps it may not fail at the same point on every machine.
- **A call costs more than a function call:** a round trip on a pipe, tens of microseconds, and one more for each capability call the plugin makes. Starting a plugin takes milliseconds. Give capabilities that take lists (`place_targets([…])`) where a plugin would call them many times.
- **Where there are no child processes** (the browser playground, consoles, iOS), `plugin.load` fails with `Rejected`, saying the system can't sandbox it.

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
//   greedy.kav: `on_alarm` is missing: `JobScript` has it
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
    JobError.Denied(reason) => fallback_layout(),   // "forever.kav ran out of steps: 200,000"
    JobError.NoRoom => fallback_layout(),
}
```

A plugin's capability calls can be refused too, by the program's implementation: `GameJobs.place_target` can fail with `NoRoom` or `Denied` when a job has too many targets, and the plugin handles it or passes it on.

**Loading again.** A plugin keeps no state, so loading its new source and using the new value loses nothing. A program that wants new versions while it runs watches its plugins' folder with `fs.watch` (14.3), which `kavach run --hot` leaves to the program (10.5), and loads the changed file again.

**The same on every machine.** The interpreter gives the same bits as native code (decision [0122](../../decisions/0122-floats-give-the-same-bits-everywhere.md)), and rule 5 keeps out every read that differs between machines. Programs that run a simulation together (lockstep, replays) load the same source with the same budgets, and can compare its hash first (`crypto.sha256`, 14.19).

**Generated plans** (8.9) use the same loading: a plan is a plugin with one function, run under an agent's limits.
