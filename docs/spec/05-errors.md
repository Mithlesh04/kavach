# 5. Errors

Kavach has **no exceptions**. A function that can fail says so in its signature, and the caller must deal with it. Errors cannot be silently ignored.

## 5.1 Declaring errors

`! E` after the return type lists the errors a function can return.

```kavach
type AgeError = Empty | NotANumber(text: String) | TooLarge(value: Int)

fn parse_age(text: String) -> Int ! AgeError {
    if text.is_empty() {
        fail AgeError.Empty
    }
    const n = Int(text) catch _ => fail AgeError.NotANumber(text: text)
    if n > 150 {
        fail AgeError.TooLarge(value: n)
    }
    n
}
```

- `fail value` returns an error from the function.
- A function with no return value writes only `! E`: `fn save(user: User) ! DbError`.
- `E` may be a type parameter: `fn route<P, R, E>(input: P, handler: fn(P) -> R ! E) -> R ! E` (3.4).
- **An error is always a value** (for a maintainer's review). `none` says that nothing failed, so an error type can't be optional (`! Int?`), and `fail` takes no `none` and no value that may be one, also where a type parameter would bring it in. Each is a compile error (`can-fail`) that says what to write:

  ```kavach
  fn check(problem: String?) ! Error {
      if let p = problem { fail p }    // fails only where there is one
      fail problem                     // error: `problem` may be `none`
  }
  ```
- A union that a capability's method fails with also has the variant `Denied(reason: String)`, written or not, as any capability call can be refused (8.2).
- Error types are ordinary types, so `fail` in a `! Error` function takes a value of any type (5.5). In any other, a value that isn't of its error type is a `type-mismatch`. An error's message is the text `print` shows for it (1.11), its name and fields: `AgeError.TooLarge(value: 200)` ending `main` prints `error: TooLarge(value: 200)`.

## 5.2 try: pass the error on

`try` returns the error to your caller if the call fails.

```kavach
fn load_profile(path: String) -> Profile ! ProfileError {
    const text = try read_file(path)
    const profile = try parse_profile(text)
    profile
}
```

`try` works when the callee's error is part of the caller's error type. For example, `ProfileError` could be `type ProfileError = FileError | ParseError`. Into a function whose `!` doesn't hold it, or that has none, it is a compile error (`can-fail`, 13.6).

A built-in method that takes a function (`map`, `filter`, `sum`, `sort_by`, `Shared.update`, …) passes that function's error on: given a function that can fail with `E`, the call can fail with `E`, and the method stops at the first error. `update` then leaves the shared value as it was. A function written in Kavach does the same by saying so in its types (3.4).

```kavach
fn price(o: Order) -> Decimal ! PriceError { … }

const prices = try orders.map(price)              // fails with the first order's PriceError
const total = orders.sum(o => price(o) catch _ => 0.0)  // handled inside: can't fail
```

`try` or `catch` on something that can't fail is a warning (`can-fail`), and does nothing. Neither takes a block: `try { … }` is a block's value, and a call inside it that can fail still needs a `try` of its own.

**Which calls need `try` or `catch`?** Every call of a function whose type has a `!`. What you give it makes no difference, even when you can see that it can't fail (a maintainer decided this, 2026-12-15).

There is one exception: a conversion of text written in the call. The compiler reads `Int("2")` itself, so it is the number `2` and needs no `try`. `Int("two")` is a compile error (2.1).

```kavach
const word = try regex.new("[a-z]+")     // needs `try`: `regex.new` gives `Regex ! RegexError` (14.8)
const two = Int("2")                     // no `try`: the compiler read the number
```

## 5.3 catch: handle the error here

```kavach
const age = parse_age(input) catch 0                    // use a default

const age = parse_age(input) catch e => {               // run code with the error
    print(`Bad input: {e}`)
    0
}
```

A handler may also leave instead of giving a value: `return` from the function, or `break` or `continue` in a loop, with or without the error's name: `Int(line) catch continue`.

More about handlers:

- After a call that gives nothing, the handler gives nothing: `save(user) catch e => print(e)`. A value there is a `type-mismatch`.
- A handler that gives `none` makes the whole optional, as a branch does (2.7): `parse_age(input) catch none` is an `Int?`. So does one where only some branches give it: `catch e => match e { AgeError.Empty => none, _ => 0 }` (for a maintainer's review).
- **A handler that can fail needs a handler of its own,** right after it. `a() catch b() catch c` is `a() catch (b() catch c)` ([decision 0307](../decisions/0307-catch-groups-to-the-right.md)): if `a` fails, `b` is tried, and if `b` fails, `c` is the value. The last `catch` handles `b`'s error, not `a`'s:

  ```kavach
  const n = primary() catch backup() catch 0            // 0 when both fail
  const m = primary() catch backup()                    // error: `backup` can fail: handle the error
  const k = primary() catch e => backup(e) catch e2 => {   // a name for each error
      print(`{e}, then {e2}`)
      0
  }
  ```

  Each of them gives a value of the type the first call gives, or leaves. They may be as many as you like. `try a() catch b()` is `(try a()) catch b()`, where the `catch` does nothing, as `try` has passed the error on.
- A `match` on the error names only variants it can hold: one its type doesn't have is `unknown-name`, one of another type a `type-mismatch` (2.6).

A call's `catch` handles that call's own error, never one raised while its arguments are worked out: a `fail` or `try` in an argument leaves the function, as it would with no `catch` around the call.

```kavach
fn find(text: String) -> String ! AppError {
    lookup(try parse(text)) catch e => {     // `e` is a `LookupError`: a bad `text` leaves `find`
        return `nothing: {e}`
    }
}
```

```kavach
for line in lines {
    const n = Int(line) catch _ => {
        continue                                      // skip lines that aren't numbers
    }
    total += n
}
```

## 5.4 match: handle each case

```kavach
match parse_age(input) {
    ok(age) => print(`Age is {age}`)
    err(AgeError.Empty) => print("Please enter an age")
    err(AgeError.NotANumber(text)) => print(`'{text}' is not a number`)
    err(AgeError.TooLarge(value)) => print(`{value} is too large`)
}
```

## 5.5 The Error catch-all

For scripts and application code that just wants to stop on any error, `! Error` accepts every error type:

```kavach
fn main() ! Error {
    const config = try load_config("app.toml")
    const users = try fetch_users(config.api_url)
    print(`Loaded {users.len()} users`)
}
```

When `main` returns an error, the program prints it and exits with code 1. An error with fields prints as `print` shows it (1.11): `error: NotFound(path: "a.txt")`.

When a script has no error type of its own to give, `Error(message)` makes an error that is only its message:

```kavach
fn check(age: Int) -> Int ! Error {
    if age < 0 {
        fail Error(`age can't be negative: {age}`)
    }
    age
}
```

Printing such an error prints its message.

An `Error` keeps the error it holds, and a `match` can ask which one it is: name the variant with its type, and end with `_` ([decision 0050](../decisions/0050-match-on-an-error-names-its-type.md)):

```kavach
const settings = load(path) catch e => match e {
    FsError.NotFound(path) => defaults(),
    JsonError.Syntax(line, column, message) => panic(`{path}:{line}: {message}`),
    _ => panic(`can't load {path}: {e}`),
}
```

- An arm matches when the error is of that type and that variant, whatever `context` was added to it (5.7), and whichever way it became an `Error`: an error of a union of error types (2.6) that `try`, `fail` or a task's `.wait()` gave on is still the member it was.
- The type's name is required: `NotFound` alone is an error, since an `Error` belongs to no single type.
- The `match` must have a `_` arm (or a name), since an `Error` can hold any type, `Error("message")` too.

Use specific error types in libraries and `pub` APIs, so callers know exactly what can go wrong.

## 5.6 Panics

A **panic** is a bug, not an expected failure. It stops the current task. Panics happen on:

- a contract violation (chapter 7)
- an out-of-range index (`list[99]`)
- integer overflow
- integer division or remainder by zero
- `.unwrap()` on `none`
- running out of stack (very deep recursion, 3.8)
- asking for more memory than Kavach allows in one go, such as `"ab".repeat(n)` asking for more than 1 GB of text, a range made into a list of more numbers than 1 GB holds, each counted at its own size (8 bytes for a 64-bit number, 4 for a 32-bit one, so at most 134,217,728 `Int`s; a number wider than 64 bits at its width rounded up to whole 8-byte words, 16 bytes for 128 bits and 32 for 256), as `(0..9223372036854775807).to_list()` (`out of memory: a list of the N numbers of a range`), or a list grown past its limit (2.2). A range's `to_list()`, and the other calls that ask for one large block, fail with a `MemoryError` instead when the program handles it (5.10)
- JSON text of more than 1 GB, written or printed (2.12), and any other value shown as text of more than 1 GB, by `print`, `debug`, a template or `String(v)` (1.11): `out of memory: a value shown as text of more than 1 GB: print it in parts, one at a time`. Showing stops as soon as the text passes 1 GB, so a small value that holds one part many times over panics too, and quickly
- an explicit `panic("message")`, which may stand anywhere a value or a statement may: in a `match` arm, an `if`, or a line of its own

`panic(message)` gives no value and never returns, so a `catch` handler may hold it too:

```kavach
fn ratio(a: Int, b: Int) -> Int {
    if b == 0 {
        panic(`ratio of {a} to nothing`)
    }
    a / b
}
```

**When the machine itself runs out of memory**, which Kavach can't see coming, the whole program ends: native code exits with code 101 and `panic: out of memory (asked for N bytes)`, or the system ends it first (on Linux, code 137). The interpreter, a tool for development, may end without that message. A server that must survive this caps what one request may ask for, as `ServeLimits` does (14.11).

Panics are not caught by normal code. An agent handler that panics is stopped, logged in the audit log, and the agent keeps serving other requests: the send that started it fails with `panicked: <message> at <file>:<line>` (8.8, [decision 0076](../decisions/0076-every-send-to-an-agent-can-fail.md)).

**Containing a panic.** To keep one part's bug from stopping the rest (a window's component, a plugin, one request's work), run that part in a task. Its panic stops only that task, and `.wait()` gives it as an `Error` (9.1, [decision 0065](../decisions/0065-a-panic-stops-only-its-task.md)). There is no other way to catch a panic, on purpose: a maintainer chose this over a new block (2026-12-02):

```kavach
fn show(panel: Panel) -> View {
    const drawing = spawn panel.render()
    drawing.wait() catch e => {
        print(`{panel.name} failed: {e}`)
        View(text: "This part couldn't be shown.")
    }
}
```

**What a panic frees.** A panic that stops a spawned task (9.1) or an agent's handler unwinds the calls it stops, as Rust's does: each call lets go of what its variables held. Their `drop`s (6.1) run after the panic is printed and before the task ends, so `.wait()` gives the error after them: the innermost call's values first, and in each call the last made first. A `drop` that panics then ends the program with code 101. In a task that had not panicked, a `drop` that panics stops that task as any panic does, and the values still waiting drop all the same. A panic in the main task ends the program at once, freeing and dropping nothing (5.8) ([decision 0160](../decisions/0160-a-panic-frees-what-its-task-held.md)).

```kavach
type Guard: Drop {
    name: String

    fn drop(self) {
        print(`released {self.name}`)
    }
}

fn work(at: Int) -> Int {
    const g = Guard(name: "work")
    const xs = [1]
    xs[at] + g.name.len()       // panic: index 3 is out of range
}

fn main() {
    const t = spawn work(3)
    const n = t.wait() catch _ => 0   // "released work" is printed first
    print(n)                          // 0
}
```

Not freed yet: the parts of a value being built when a later part panics (`[make(), f()]` with `f` panicking), and a collection a panic stops in the middle of changing (`list[i] = v` out of range). On macOS, native code frees nothing on a panic yet, and runs no `drop`.

**Where a panic points.** A panic shows `at` the line where it happened. When that line is in the standard library's own code, the panic shows the line of the program's code that called into the library instead: the call that passed the wrong value, which is the line a person can change. The library's own line comes under it, as `  inside <file>:<line>`, for whoever looks into the library. A `require` of a library function points at the call the same way, as the caller has the bug (7.1). A crash report (14.30) still lists the library's functions that were running.

```kavach
use std.tensor

fn main() {
    let a = tensor.of_rows([[1.0, 2.0]])            // shape [1, 2]
    const b = tensor.of_rows([[1.0], [2.0], [3.0]]) // shape [3, 1]
    print(a @ b)    // panic: `@` needs [1, 2]'s last size (2) to match [3, 1]'s …
}                   //   at main.kav:6
                    //   inside std/tensor/ops.kav:<the library's line>
```

**The calls that led to a panic.** Under its place, a panic also prints each call of the program's code that led there, innermost first, in the error trace's form (5.8): one `  at <file>:<line>` line for each, where the call is ([decision 0293](../decisions/0293-calls-that-led-to-a-panic.md)).

```kavach
fn price(of: [Int], at: Int) -> Int {
    of[at]                          // line 2
}

fn total(prices: [Int]) -> Int {
    price(prices, 0) + price(prices, 3)
}

fn main() {
    print(total([4, 5]))
}
```

```
panic: index 3 is out of range: the list has 2 items
  at main.kav:2
  at main.kav:6
  at main.kav:10
```

- Only places are printed, never a value an argument had, as it may be a secret (8.7).
- A call of a lambda counts too, and so does reading a stream (2.22): when a step of a kept stream panics, the list has the line of the step and the line that read it, such as the `for`. Calls in a row on one line show it once, and a call in the standard library's own code adds no line.
- The `…` line doesn't end such a row. When a function calls itself on line 2, the trace is `at main.kav:2`, then `… 11 more calls`, then the line that called it first: line 2 isn't shown again for the outer calls.
- Of more than 20 calls, as in a deep recursion, only the 10 innermost and the 10 outermost are shown, with `  … <n> more calls` between them. A native program that ran out of stack may be millions of calls deep: past 100,000, the list ends with `  … over <n> more calls`, and the outermost are not shown.
- In a task, the list ends at the `spawn`; in an agent's handler, at the send.
- The program writes no call of a `drop` (6.1). When one panics, `kavach run` also lists the line of the statement or the function whose end ran it; a native program may leave that line out.
- The calls are gathered only once there is a panic, so a program that doesn't panic runs as fast. A native program (`kavach run --native` and `kavach build`) holds a table of where each call is, 8 bytes a call, that nothing reads before.
- The compiler puts small functions into their callers, and their calls are listed all the same.
- A library made by `kavach build --lib`, a program for a board (10.19) and code swapped in by `kavach run --hot --native` print the panic's own place only.

Integer overflow is **always checked**, in debug and release builds alike. A silent wrap-around is a security bug. When wrapping is intended, say so: `a.wrapping_add(b)`. When overflow is possible and should be handled, use `a.checked_add(b)`, which returns `none` on overflow (also `checked_sub`, `checked_mul`, `checked_div`; `checked_div` returns `none` for a division by zero too).

## 5.7 Adding context

`context` adds a short explanation to an error that `try` passes on:

```kavach
fn load_settings() -> Settings ! Error {
    const text = try read_file("app.toml") context "loading settings"
    try parse_settings(text) context "reading app.toml"
}
```

`context` takes any `String`: a literal, a template, a call, or an expression with operators in parentheses, worked out only when the call fails. A `try` takes one `context`; wrap the error again where a caller passes it on. The error's message becomes `loading settings: <original message>`; with empty text it stays as it was. The original error value is kept, so callers can still `match` on it.

The name a `catch` or a `match` gives the error has both. Printed, put in text or failed again, the error shows its context. Used as a value of its own type, it is the original error, whatever that type is:

```kavach
fn size_of(text: String) -> Int ! String {
    if text.is_empty() {
        fail "empty"
    }
    text.len()
}

fn load(text: String) -> Int ! String {
    try size_of(text) context "loading"
}

const size = load("") catch e => {
    print(e)               // loading: empty
    print(e.upper())       // EMPTY
    e.len()                // 5
}
```

## 5.8 When a program stops

| What happened | Printed to standard error | Exit code |
|---|---|---|
| `main` returned an error | `error: <message>` | `1` |
| `main` returned the error of a task's panic, which was printed when it happened (9.1) | `error: the panic above ended the program` | `1` |
| A panic in the main task | `panic: <message>`, then `  at <file>:<line>`, then `  inside <file>:<line>` for a panic in the standard library's code, then a `  at <file>:<line>` for each call that led there (5.6) | `101` |
| Ctrl+C (`SIGINT`) | nothing | `130` |
| The terminal or console closed (`SIGHUP`) | nothing | `129` |
| `SIGTERM` (how Docker and systemd stop a program; on Windows, logging off or shutting down) | nothing | `143` |
| `SIGUSR1` or `SIGUSR2`, once a hold named it (below) | nothing | 128 plus the signal's number |

Ctrl+C, a closed terminal and `SIGTERM` end the program the way `cli.exit` does: what it printed is flushed, and logs and traces are sent before it ends ([decision 0062](../decisions/0062-crashes-restarts-and-clocks.md)). A second Ctrl+C ends it at once.

These exits run no `drop` (6.1): a value's cleanup is skipped, so a `TempFile` stays on the disk. Work that must be cleaned up on a stop takes a hold with `cli.on_stop` (below) and cleans up itself.

**Finishing before a stop.** A program with work it must not cut off (requests being answered, a file half written, a queue to empty) takes a hold with `cli.on_stop(grace)` (14.6). While a hold is kept, the first stop signal doesn't end the program: `hold.asked()` turns `true`, and the program finishes what it is doing. It ends, with the signal's exit code, once every hold is let go of with `hold.done()`, or when the longest `grace` has passed, or when `main` returns; a second signal ends it at once. `http.serve` takes a hold of its own, so a server turns new connections away and finishes the requests under way before the program ends (14.11, [decision 0088](../decisions/0088-finishing-before-a-stop.md)).

```kavach
use std.cli
use std.time

fn main() uses Clock {
    const hold = cli.on_stop(grace: 30.seconds)
    while not hold.asked() {
        work_a_little()
    }
    save_progress()         // Docker's SIGTERM: this still runs
    hold.done()
}
```

**Signals that warn a job.** A batch scheduler can warn a job before it ends it: Slurm's `--signal=USR1@120` sends `SIGUSR1` two minutes before the time limit. A hold names such signals with `also`: `StopSignal.Usr1` for `SIGUSR1`, `StopSignal.Usr2` for `SIGUSR2`. Once a hold has named one, that signal stops the program as `SIGTERM` does, for the rest of the run: `hold.asked()` turns `true`, every hold gets its grace, and the program ends with exit code 128 plus the signal's number (138 for `SIGUSR1` on Linux, 158 on macOS). A signal no hold has named keeps the system's default: it ends the program at once.

```kavach
use std.cli
use std.time

// #SBATCH --signal=USR1@120
fn main() uses Clock {
    const hold = cli.on_stop(grace: 110.seconds, also: [StopSignal.Usr1])
    while not hold.asked() {
        train_a_step()
    }
    save_checkpoint()       // Slurm's warning: this runs before the limit
    hold.done()
}
```

- A spot instance, a preempted cloud machine or a Kubernetes pod being taken away gets `SIGTERM`, so it needs no name.
- Windows has no `SIGUSR1` or `SIGUSR2`: naming them does nothing there, so the same program runs on a laptop and on a cluster. Windows' own stops (Ctrl+C, Ctrl+Break, closing the console, logging off, shutting down) stop the program as the table above says.

In a debug build, `kavach run` and `kavach run --native` ([decision 0258](../decisions/0258-debug-and-release-builds.md)), an error also records every `try` it passed through. When `main` returns the error, this **error trace** is printed below the message, so you can see the path the error took without a debugger. An executable from `kavach build`, with `--release` or without, prints the message only, and its code records nothing. Both debug kinds print the same trace: one `  at <file>:<line>` line for each `try`, the innermost first, in the form of a panic's place (above):

```
error: NotFound(path: "app.toml")
  at config.kav:12
  at main.kav:4
```

A `try` in the standard library's own code adds no line. A `context` keeps the trace: the error it wraps is the same error. A `catch` that handles the error ends its trace, so an error a handler fails with again starts a new one, from the next `try` it passes (for a maintainer's review):

```kavach
fn load() -> Config ! Error {
    read_config() catch e => fail e     // the trace of `read_config`'s tries ends here
}
```

These messages never go to standard output, so a program's real output stays clean.

## 5.9 Watching for NaN

A float operation with no answer gives `NaN`, as IEEE 754 says: `0.0 / 0.0`, `inf - inf`, `math.sqrt(-1.0)`. The program goes on, and the `NaN` spreads through every sum it touches, so a model's loss turns into `NaN` far from the bug. The **NaN watch** stops the program at the first operation that makes one, and names it:

```toml
[run]
watch_nan = true
```

```kavach
fn mean(xs: [Float]) -> Float {
    let total = 0.0
    for x in xs {
        total += x
    }
    total / Float(xs.len())      // 0.0 / 0.0 for an empty list
}

fn main() {
    print(mean([]))
}
```

```
panic: NaN watch: 0.0 / 0.0 gives NaN
  at mean.kav:6
```

- **Watched:** the operators `+`, `-`, `*`, `/`, `%` and `**` on `Float` and `Float32`, `+=` and the others too, and `std.math`'s functions of floats (14.5), as the program's code writes them. When one gives `NaN`, the program panics (5.6) with the operation and its operands: `NaN watch: inf - inf gives NaN`, `NaN watch: math.sqrt(-1.0) gives NaN`. `math.pow(x, y)` shows as `x ** y`. A `NaN` that comes from outside, from a file or `Float.parse`, stops the program at the first watched operation it reaches.
- **Not watched:** the standard library's own code, which makes `NaN` on purpose (a missing value in a table, 14.34); methods of lists, such as `sum`; and a `map` that runs on the GPU (15.2).
- **Turning it on:** `watch_nan = true` under `[run]` in `kavach.toml` (10.11), or `--watch-nan` for one run or build: `kavach run --watch-nan train.kav`. It works the same in the interpreter, `kavach run --native` and `kavach build`, which names it in the program's build line (10.5). `kavach test` doesn't watch: a test may make `NaN` on purpose, to check what a function does with it.
- **Its cost:** off, as it is by default, nothing: the checks are compiled only into a program that asks for them. On, each watched operation goes through the runtime and is checked, so a loop of float arithmetic runs about seven times slower; it is for finding a bug, not for production.

## 5.10 Running out of memory

A program that asks for one large block of memory, sized by a number it worked out, may not get it. A trainer then wants to try a smaller batch, and a server to turn one request away, not to stop. So **the calls that ask for one large block** can fail with a `MemoryError`, a built-in error type that holds its message, as `SizeError` does (2.9). The small allocations every program makes (an item pushed, a text joined, a record made) are never errors ([decision 0183](../decisions/0183-a-typed-error-for-big-allocations.md)).

```kavach
use std.tensor

fn batch(rows: Int) -> Tensor<Float32> {
    tensor.zeros<Float32>([rows, 4096]) catch _ => batch(rows / 2)   // too big: half as many rows
}
```

| Call | Fails with a `MemoryError` when |
|---|---|
| `r.to_list()` of a range (2.2) | its list would take more than the 1 GB Kavach makes in one go (5.6) |
| `s.repeat(n)` of text (14.2) | its text would take more than the 1 GB Kavach makes in one go (5.6), or the system won't give it |
| `tensor.full`, `zeros`, `ones`, `eye`, `arange`, `linspace`, `random`, `normal`, `random_from`, `normal_from` (14.33) | its numbers would take more than the machine's physical memory (`system.memory().total`, 14.25), each counted at its own size, or the system won't give their memory. Under `kavach test` the limit is 1 GB, counted the same way, so a generated shape never takes the machine's memory (11.9). `arange` works out how many numbers it makes before it makes any |
| `crypto.random_bytes(n)` (14.19) | `n` is past the 1 GB Kavach makes in one go (5.6), or the system won't give `n` bytes |

**Not handled, it is a panic** (a maintainer, 2026-12-06). A call whose only error is `MemoryError` may be written without `try`, `catch` or `match`. When it fails there, the program panics with the error's message, as it did before `MemoryError` existed (5.6). So a script that makes a tensor writes nothing new, and only code that can do something better handles it. This is the one error that may go unhandled: a call that can fail with any other error, alone or with `MemoryError`, still needs `try`, `catch` or `match` (5.2).

```kavach
fn main() {
    const x = tensor.zeros<Float>([1 << 62])   // panic: out of memory: no room for 4611686018427387904 items
}
```

- `try` passes it on as any error: a function that writes `try tensor.zeros(…)` says `! MemoryError` (or an error type that holds it, or `Error`). A program's own function may say `! MemoryError` too, and its callers then choose in the same way.
- Its message starts with `out of memory:`, as the panic's did, so a generated test that meets it unhandled counts the case as too big for one go (11.2).
- **Where a streamed form exists, the message names it.** A list that is read only once doesn't need to be built: a range read by a chain needs no more memory than one item (6.1), and a source read as a `Stream<T>` neither (2.22). So a range's `to_list()` says so: `out of memory: a list of the N numbers of a range: a chain reads them one at a time, as (a..b).map(f).sum() does, with no list`.
- **The system decides what it can give.** Windows refuses a block past what its memory and page file can hold. Linux refuses one larger than its memory and swap together, but may give one it can't back and end the program later, when the block is filled (code 137, 5.6). A program that must not be ended that way compares the size it needs with `system.memory().available` first (14.25).
- **GPU memory never fails a call.** A list or tensor that doesn't fit in a GPU's memory moves others out of it, or runs on the next device or the CPU (15.6, 15.7). Only main memory can be short.
- **How much a run took.** `process.peak_bytes()` gives the most memory the program has held so far, for a run's record (14.23).
- A range of numbers wider than 64 bits (2.1) fails the same way: `(a..b).to_list()` checks its count before it makes the list, even though such a range is a list as soon as it is written. Read by another list method, as `(a..b).map(f)` is, its list past 1 GB is still a panic (5.6).

## Open questions

- **More signals that warn a job** (5.8): `also` names only `SIGUSR1` and `SIGUSR2`. Slurm's `--signal` can send others (`SIGQUIT`, `SIGXCPU`); add them when a scheduler needs one.
- **More calls that fail with `MemoryError`** (5.10): reading a whole file (`fs.read`, naming `fs.lines`) and parsing a whole JSON text (`json.parse`, naming `json.items`), once streams are built (2.22).
- **Each task's peak memory** (5.10), for run records of work spread over tasks. `process.peak_bytes()` counts the whole program. A task's own count needs the runtime to charge each allocation to the task running, which costs every allocation a little, so it would be compiled in only when a program reads it (decision 0024). Open: what a task's memory is when one task makes a value and another frees it (charged to the maker until it is freed, wherever that is, is the simplest), and whether it is `t.peak_bytes()` on a `Task` or a block that measures what runs inside it.
- Where a panic in the standard library points (5.6): at the program's innermost call into the library that is running, as Rust's `#[track_caller]` points at the caller, with the library's line under it (a maintainer chose this, 2026-11-29). Still open: a package's (10.12) panics still point inside the package, and a library function called through a function value points inside the library in native code. Native code pays for it only on calls of library functions that can panic: two quick calls into the runtime each.
- The NaN watch (5.9, chosen 2026-11-23, for a maintainer's review): a setting read when the program is compiled, so it costs nothing when off, rather than a check while it runs or the processor's floating-point traps (fast when on, but each system reports them its own way). It watches the program's own code and stops at the first `NaN`, even one that came from outside; not yet the methods of lists (`sum`, `mean`) or the GPU.

Decisions are recorded in [0013](../decisions/0013-core-language-decisions.md).
