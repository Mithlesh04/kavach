# 14.1 How it is organized

- The **prelude** (10.2) is always available: built-in types, their methods (14.2), `print`, `debug`, `panic`, `env`.
- Every other module is brought in with `use`, then used through its name:

  ```kavach
  use std.fs

  fn main() {
      const text = fs.read_text("notes.txt") catch ""
  }
  ```

- `use std.time.{Date, utc}` names a module's public types and functions that are written in Kavach directly: `Date(year: 2024, month: 1, day: 2)` makes one, checked as any type is. One name needs no braces: `use std.time.Date`. A function the runtime provides can't be named alone: `use std.fs.{read_text}` or `use std.fs.read_text` is a compile error that says to write `fs.read_text`.
- A standard library type is named without its module, as `AppWindow` or `Json` are, in every module that has no type of that name itself. Two standard modules may have a type of one name: `std.gpu` and `std.system` both have a `Screen`. Then the name alone means the one from the module that this module `use`s. A type from a module it doesn't `use` never wins over one it does, even when a module it uses uses that other module itself. A type that only an inner part of a module has, which can't be written through that module, doesn't count: with `std.gpu` and `std.http`, `Frame` is std.gpu's, as there is no `http.Frame`. If it uses both modules, or neither, the name alone is a compile error that names both, and the type is written through its module (for a maintainer's review):

  ```kavach
  use std.window
  use std.gpu                          // std.gpu uses std.system, which has a `Screen` too

  fn draw(screen: Screen) ! GpuError { // std.gpu's `Screen`: this module uses std.gpu
      const frame = try screen.frame()
      frame.show()
  }
  ```

  ```kavach
  use std.gpu
  use std.system

  fn draw(screen: Screen) { }          // error: `Screen` is a type of `std.gpu` and `std.system`
  fn show(screen: gpu.Screen) { }      // fine
  ```

- A function in a module that touches the outside world needs that capability (8.1). `fs.read_text` needs `Fs`, so a function calling it needs `uses Fs` (or infers it).
- Functions that can fail return errors as values (chapter 5). `std.fs` errors are an `FsError` union that code can `match` on (14.3), and so are `std.regex`'s: `RegexError.BadPattern(at)` (14.8). The other modules' errors print as a clear message.
- Most of `std` is written in Kavach, in `stdlib/` (it ships with the compiler). The parts that need the operating system (files, clocks, the terminal) or exact low-level work (regex engines) are provided by the runtime. A program can't tell the difference.
- That Kavach code is built on functions the runtime provides, which work by a number or give raw text: the ones the built-in catalog marks `std` ([decision 0168](../../decisions/0168-one-built-in-catalog.md)), such as those whose names end in `_id` (`process.start_id`, `window.open_id`, `log.metric_id`), `log.trace_id_text`, `log.traceparent_text`, `fs.stat` and `cli.stop_hold`. They are for the standard library only, and `m.members()` (14.32) and completion leave them out. A program calls the functions built on them, and a call to one anywhere else is a compile error (`WrongPlace`):

  ```kavach
  use std.log

  fn main() {
      log.metric_id(0, "orders", 1.0)     // error: for the standard library only
  }
  ```

| Module | What it has | Capability |
|---|---|---|
| prelude | Methods of numbers, text, lists, dicts and sets (14.2) | none |
| `std.fs` | Files and folders (14.3) | `Fs` |
| `std.time` | Clocks, waiting, dates and times of day (14.4) | `Clock` to wait; reading the time needs none |
| `std.math` | Math functions and constants (14.5) | none |
| `std.io` | Reading the terminal (14.6) | `Console` |
| `std.cli` | Command-line arguments and exit codes (14.6) | `Env`; `cli.on_stop` needs none |
| `std.regex` | Regular expressions (14.8) | none |
| `std.json` | JSON text to and from `Json` values and typed values ([2.12](../02-types/12-json.md)) | none |
| `std.text` | Numbers found in text, Unicode normal forms (14.9) | none |
| `std.collections` | Chunks, zip, unique items, counting (14.9) | none |
| `std.test` | `Sample` and `Gen`, for types that make their own generated values (14.7) | none |
| `std.log` | Log events the program defines (14.12) | none |
| `std.term` | Colors and styles for the terminal (14.13) | `Console` |
| `std.grpc` | gRPC clients and servers from Kavach types (14.14) | `Net` |
| `std.net` | TCP connections and UDP datagrams (14.10) | `Net` |
| `std.http` | HTTP clients and servers (14.11) | `Net` |
| `std.random` | Random numbers (14.15) | `Random` |
| `std.agents` | A durable agent's call key, and the approvals that wait (14.16) | none; `Approvals` to list or answer approvals |
| `std.clipboard` | The system clipboard (14.17) | `Clipboard` |
| `std.uuid` | UUIDs: reading, writing, `v4` and `v7` (14.36) | `Random` to make one |
| `std.memo` | A function's last result, kept while its props stay the same (14.37) | none |
| `std.video` | Video packets from canvases and pictures from packets, through the system's own frameworks (14.38; encoding built on Windows, decoding not yet) | none; `Window` to read a canvas or make a texture |
| `std.plugin` | Kavach source loaded while running, in a sandboxed process of its own, granted only the program's own capabilities ([8.10](../08-capabilities-and-agents/10-plugins.md); built on Linux and Windows) | none; what the implementations it is given use |
