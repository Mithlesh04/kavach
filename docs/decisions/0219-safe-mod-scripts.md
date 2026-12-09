# 0219. Safe mod scripts: Kavach source, checked at load, run in the interpreter

- **Status:** Proposed (design only, not built; for a maintainer's review)
- **Date:** 2026-12-09
- **Changes, once accepted:** spec [8.10](../spec/08-capabilities-and-agents/10-plugins.md) (new); the `std.plugin` row in spec [14.1](../spec/14-standard-library/01-organization.md); a new crate `runtime/plugin`; the glue for `plugin.load` in both backends

## Context

Games let players and creators add content. Some of it is code: a job layout that places targets when the alarm goes off, a rule for a custom race. Today a mod is usually Lua, C# or a native library, and a bad mod can read the player's files, open network connections, hang a frame or crash the game. Kavach's platform page promises better: "Mods are Kavach code limited by capabilities" ([platform.md](../vision/platform.md#games)), and plugins for services are "loaded as sandboxed Kavach code" there too.

The first user is VAULTFALL, on the Swarm engine. Its plan (Swarm 1.0, Phase 4) asks for "sandboxed creator scripts, limited by capabilities": job layouts may use small scripts, and a creator may change targets, stashes and routes, never physics, police strength or scores. What the game's design adds:

- **Native code.** The game calls C (Jolt), so it runs only as native code (`kavach build`, `kavach run --native`). Mods must run inside a native program.
- **Same results everywhere.** Co-op and leaderboard replays need the simulation to give the same bits on every machine (decision [0122](0122-floats-give-the-same-bits-everywhere.md)). A mod that runs during a job must do the same, and fail the same way on every machine.
- **Reviewed by a person.** Every creator item gets a person's review and a "creator-safe" tag, so a mod should be readable.
- **The frame budget.** A mod must not hang the game.

What exists already:

- Capabilities (8.1, 8.2): code names what it touches, and the compiler checks it. A game can declare its own capability (`capability Jobs { … }`) and give its implementation.
- Agents (8.3, 8.8): a `can` list narrows what code may use, checked at compile time; `start` takes an implementation for each declared capability.
- Generated plans (8.9, Phase 4): `Plan.compile(source, grant: [...])` already promises Kavach source compiled while running, rejected when it uses something outside its grant.
- The interpreter (decision [0014](0014-development-interpreter.md)): it runs the whole language with the same results as native code, checked by the conformance suite. It already runs outside the command line: the browser playground builds it for `wasm32-wasip1` (decision [0078](0078-browser-playground.md)).
- Interface values (2.15, decision [0029](0029-interface-values.md)): a value of any type that implements an interface.
- No state shared through modules: a module constant can't hold a `Shared`, a task or a channel (1.13), so a file of functions keeps no state between calls.

## Options

### A. Kavach source, checked when loaded, run in the interpreter (recommended)

The game embeds Kavach's front end and interpreter, only when it uses `std.plugin` (decision [0024](0024-pay-only-for-what-you-use.md)). `plugin.load<T>(name, source, …)` checks the mod's source as a file of its own, with only what the game grants, and gives a `T`, an interface the game declares. Each call of one of `T`'s methods runs the mod's function of that name in the interpreter.

- **Safety.** Three walls, each reusing a rule that exists. (1) The checker: every effect in Kavach needs a capability, and a mod gets none of the built-in ones, only the game's own declared capabilities, each answered by code the game wrote. `unsafe`, `extern`, `Foreign`, agents, tasks and the reads that need no capability but differ between machines (the clock, the machine) are load errors. A mod that oversteps never runs. (2) The interpreter is safe Rust: a mod's bug can't reach the game's memory. (3) Budgets: each call has a number of steps and bytes; past them the call fails with `Denied`. The weak point is that a bug in the checker or the interpreter is a hole, with no second wall behind it. Mitigation: a small allowed surface, generated hostile mods in the tests, and an OS sandbox around whole plugins later for servers that run strangers' code.
- **Hot reload.** A mod keeps no state between calls (1.13), so loading it again and using the new value loses nothing. The game watches its mods folder with `fs.watch`, which `--hot` leaves to the program (10.5).
- **Determinism.** The interpreter gives the same bits as native code (0122, the conformance suite). Steps and bytes are counted by rule, not measured, so a mod runs out at the same step on every machine. No clock, no machine reads, no tasks: a call's result depends only on its arguments and on what the game's capabilities answer.
- **Performance.** A tree-walking interpreter: much slower than native code (to be measured on a job script before building). Fine for scripts that run on events (a job starts, an alarm goes off), not for work per entity per frame. Loading checks the source: about the time `kavach check` takes on a file that size. A later version can compile mods with Cranelift where the platform allows run-time code, behind the same API.
- **Cost.** A new crate, `runtime/plugin`, linking the front end and the interpreter into native programs that use `std.plugin`: the program grows by a few MB (to be measured). Glue in both backends that copies arguments and results between native values and the interpreter's, for plain data only. The interpreter can't call C, and a mod can't either, so nothing is lost there. Consoles and iOS forbid code made while running; an interpreter is allowed there.

### B. Kavach compiled to WebAssembly, run in an embedded WASM engine

Creators build their mod with the Kavach toolchain into a `.wasm` file; the game runs it in an embedded engine (`wasmtime` or `wasmi`), with its granted capabilities as the module's imports.

- **Safety.** Two walls: the checker when the mod is built, and WASM's own isolation of memory, which holds even if the mod was not made by Kavach. Fuel metering is built into both engines.
- **Hot reload.** Load the new module. The same as A.
- **Determinism.** WASM's float results are exact except NaN bits, which differ between engines and machines unless the engine makes them canonical (`wasmtime` can, at some cost); 0122's promise must be checked again for a third backend.
- **Performance.** The fastest with `wasmtime`'s compiler, but that is code made while running, which consoles and iOS forbid; `wasmi` is an interpreter again.
- **Cost.** The highest: Kavach has no WASM backend for programs yet (decision [0005](0005-backends-cranelift-llvm-wasm.md) plans it through LLVM, for Phase 4); an outside engine as a new dependency (`wasmtime` is several MB more and its own record); a copying ABI for records and lists across WASM memory; creators need the whole toolchain. Mods are binary files, which a person can't review: the source must ship beside them, and nothing proves the binary came from it.

### C. Native libraries, through `extern c library` (rejected)

The game loads each mod as a DLL or shared object (10.7 already does this for plugins).

- **Safety.** None. Machine code can do anything the game can: capabilities can't be checked in it. Loading it needs `unsafe` (10.7).
- **Hot reload.** Possible, with care for the library's own state. **Determinism:** up to the mod's compiler. **Performance:** native.
- Rejected: it is exactly the risk this feature removes.

### D. A small script language of its own, or data with expressions (rejected)

Mods as data (VAULTFALL's job files) plus a small expression language, as `limit` blocks are (8.3).

- **Safety.** The strongest by size: only what the little language has.
- **Hot reload, determinism.** Easy.
- **Performance.** An interpreter of its own, small.
- Rejected: a second language to specify, check, teach and give tools to, and creators hit its walls at once (no functions, no lists, no types). Option A with no grants is already that: pure Kavach functions, with every tool Kavach has.

## Decision

Option A, the smallest design that reuses what exists:

- **`plugin.load<T>(name, source, <Capability>: implementation, …, steps:, memory:)`** in a new module `std.plugin`. `T` is an interface the game declares. The capability arguments are written as `start`'s are (8.8): one implementation for each, named by its capability. It gives a `T`, or fails with `PluginError.Rejected(errors)` listing the checker's errors.
- **The mod is a plain `.kav` file** with a `pub fn` for each method of `T`: the same name, the parameters without `self`, the same result and error. It sees the game's types through `use host.{…}`: `T`, the granted capabilities, and every type their signatures name.
- **What a mod may use:** the granted capabilities, which can only be ones the game declares (8.2), never built-in ones; and the pure parts of `std`. Not: `unsafe`, `extern`, `Foreign`, `agent`, `ask`, `spawn` and tasks, embedded files, reading the time or the machine. Each is a load error.
- **Every method of `T` can be refused,** as every capability method can (8.2): its error is a union with `Denied(reason: String)`, or `plugin.load<T>` is a compile error in the game. A mod that runs past its steps or memory, or panics, fails that one call with `Denied(reason)`, and the game goes on, as after an agent's handler panics (8.8).
- **Plain data crosses:** parameters and results are copied, so they must be numbers, `Bool`, text, `Bytes`, lists, dicts, sets, optionals, tuples, and records and unions made of them. Anything else in `T`'s or a granted capability's signatures is a compile error at `plugin.load<T>`.
- **Budgets per call,** counted by rule: `steps` (each function call and each turn of a loop is one) and `memory` (the bytes the call's values hold). Both have defaults.
- **Generated plans (8.9)** later sit on the same machinery: a plan is a plugin with one function, run under an agent.

## Consequences

- A game can take mods from strangers: what a mod may touch is the game's list, read from the `plugin.load` call; a mod that asks for more is refused before it runs, with the checker's message.
- Mods are source, so a person can review them, and every machine can compare their hashes before a co-op job.
- Mods are slow next to native code. Scripts that run on events are fine; per-entity work each frame stays in the game.
- Native programs that use `std.plugin` carry the front end and the interpreter. Others pay nothing.
- The checker and the interpreter become security boundaries: their bugs are now holes. They need hostile tests (generated mods that try every forbidden thing) before this ships.
- Both backends need the glue that copies plain data across, and the interpreter needs counted steps and bytes.

## Alternatives considered

The options above. Also:

- **Running each mod in a process of its own** (an OS sandbox, a to-do item for AI work): a strong second wall, but each call crosses processes, too slow for a frame, and the OS sandbox isn't built. It can wrap whole plugins later, for servers.
- **Mods under an agent's `limit`s** (8.3): reuses more, but limit windows are measured in wall time, which differs between machines and breaks lockstep. The game counts in its capability's implementation instead.
- **Granting built-in capabilities** (`Fs.read("mods/heist")`): convenient, but then the game's grant must be read together with Kavach's narrowing rules to know what a mod can do. Only the game's own capabilities keep the answer in the game's code.
