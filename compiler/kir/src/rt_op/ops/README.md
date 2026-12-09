# compiler/kir/src/rt_op/ops

The built-in operations (`RtOp`), one list per family. `compiler/kir/build.rs` reads them in the order below and makes the `RtOp` enum and `RtOp::ALL` from them: an op's code, which native code passes to the runtime, is its place in these lists. Each op is a line `Name,`, after its doc comment (`///`). A new op goes at the end of its family's list.

These lists are also the built-in catalog ([decision 0168](../../../../../docs/decisions/0168-one-built-in-catalog.md)). The indented lines under an op name the built-in methods and standard library functions it carries out, as Kavach writes types: `String.pad_left(Int, fill: Char = default) -> String`, `fs.read_text(path: String) -> String ! FsError`. A receiver's letters (`[T]`, `{K: V}`, `Shared<T>`) are its type arguments; other capital letters are types the call settles, `F` a float's (`Float` or `Float32`, as a float literal's: `math.sqrt(x: F) -> F`); `= default` marks a parameter with a default (a method's are given by name); `inout` before a method marks one that changes its receiver in place, which must then be a variable (`inout [T].push(T)`, spec 2.2); `std` before a function marks a hook only the standard library's Kavach code may call (`std fs.stat(path: String) -> [Int] ! FsError`), which `m.members()` and completion leave out; `wait` before a line marks a call that waits or reaches the network, which the function given to `update` can't make (`wait Connection.close()`, spec 6.2), and `wait(Op)` one whose `.timeout(d)` is a wait of its own, carried out by `Op` (`wait(TaskWaitFor) Task<T>.wait() -> T ! Error`, spec 9.6; `NetDeadline` for the network's waits): the checker, lowering and the interpreter read both, and a call without such a form runs as a task with a time limit; a function's parameters all have names; `X ! E` can fail with `E`; `nothing`, or no `->`, gives nothing. Built-ins lowered without an op of their own go under a line `_,`. `build.rs` makes them into `kavach_kir::catalog`, which the checker, lowering and the interpreter read: a new built-in method is a line here and its runtime. A module's constants (`math.pi`) have no op: they are `CONSTANTS` in `kavach_kir::catalog`.

The runtime entry that carries out an op is chosen by its name's first word (`RtOp::entry` in `../groups.rs`), not by its file.

| File | Ops |
|---|---|
| `text.ops` | Text, numbers, regular expressions, panics, `std.base64` and `std.compress` |
| `collections.ops` | Lists, maps, sets, bytes, `Shared`, raw memory, drops and matrix products (`std.tensor`'s `@`) |
| `json.ops` | `std.json`: building, reading, encoding and decoding |
| `system.ops` | Files, the console, the command line, time, logs, the clipboard, serial ports, processes and random numbers |
| `media.ops` | Windows, input devices, audio, images, fonts and video |
| `net.ops` | `std.net` and `std.crypto` |
| `tasks.ops` | Tasks and channels |
| `agents.ops` | Agents, their journals and `ask` |
| `gpu.ops` | The GPU: computing, and drawing into windows (`std.gpu`) |
