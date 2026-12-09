# 11. Testing

Most languages make you write a test file for every scenario: empty list, negative number, network down, AI says no. Kavach aims for **close to zero hand-written test files**. You already describe your code with types, contracts and capabilities. `kavach test` turns that description into tests.

## 11.1 What you write, what Kavach tests

| You write | Kavach generates and checks |
|---|---|
| Types and invariants (2, 7.3) | Valid values of every type, including edge cases |
| `require` / `ensure` (7.1, 7.2) | Property tests: many inputs that meet `require`; every result must meet `ensure` |
| `example` clauses (7.6) | Concrete cases that also serve as documentation |
| Capabilities (8) | Fake implementations that return every success and every declared error |
| Agents (8.3) | Scenario exploration: AI answers, approvals, limit windows |
| `test` blocks (11.8) | Only multi-step stories the above can't express |

Nothing in the first five rows is extra work. Types, contracts and capabilities are already part of the code. Writing them makes the code clearer **and** makes it tested.

## 11.2 Every function is tested

For each function, `kavach test` (which never calls `main`: it is the program's start, not a function to test):

1. generates arguments of the parameter types (11.3),
2. keeps only arguments that satisfy every `require`,
3. calls the function, with capabilities faked (11.5),
4. checks the result.

A run **fails** when:

- an `ensure` is false,
- an invariant is broken,
- the function panics (index out of range, overflow, division by zero, failed contract of a function it calls).

A case that runs past its time budget (11.9) without panicking is **not** a failure: the input may simply ask for much work, as a shape of a million numbers does. The report lists the function as **too slow for the budget**, with that input, and its generated cases stop there; the input isn't shrunk. So is a case that asks for more memory than Kavach makes in one go (5.6), as a list of every number below the largest `Int`: it is listed as **too big for one go**. Every other panic is a failure, running out of stack (3.8) too. Shrinking a failure (11.4) stops, too, at the first smaller input that is too slow or too big, and shows the smallest found until then.

Returning a declared error is **not** a failure. Errors are values (chapter 5), so `! BankError` means `InsufficientFunds` is an expected result.

```kavach
pub fn withdraw(account: Account, amount: Decimal) -> Account ! BankError
    require amount > 0
    ensure result.balance == account.balance - amount
{ … }
```

With no test file, `kavach test` checks `withdraw` with zero balances, huge amounts, amounts with many decimal places and amounts equal to the balance. It confirms the result always satisfies the `ensure` and the `Account` invariant.

A function with no contract and no example is still checked: it must not panic for any input. The report lists it as **weakly tested** (11.7).

**Generic code is tested with built-in types.** A generic function, or a method of a generic type, is checked with built-in types put in for its type parameters. Each parameter takes the first two types, in the order `Int`, `String`, `Float`, `Float32`, `Bool`, `Decimal`, `Char`, that meet all its bounds, a method's `where` bounds too (2.9): `Int` and `String` with no bound or with `Comparable`, `Float` and `Float32` with `Floating`, `Int` and `Bool` with a bit operator's interface, and with an interface of the program's own, the built-in types the program extends with it (`extend Int: Describe`, 2.8). A parameter with `Number` or an arithmetic operator's interface (2.16) tries the floats first, so it takes `Float` and `Float32`: whole-number overflow comes with the type put in, not with the generic code, and an `Int` would report it as the code's bug. It takes `Int` only when its bounds need a whole number, as `T: Number, BitAnd` does. The first filling gives every parameter its first type, the second its second. Each filling is checked as a function of its own, named with its types, and its found cases are saved under that name (11.4):

```kavach
fn clamp<T: Comparable>(x: T, lo: T, hi: T) -> T
    require lo <= hi
    ensure lo <= result and result <= hi
{ … }

fn total<T: Number>(items: [T]) -> T { … }
```

```
✓ clamp<Int>  200 cases
✓ clamp<String>  200 cases
✓ total<Float>  200 cases
✓ total<Float32>  200 cases
```

A method of a generic type is named with the type's: `Pair<Int>.sum`.

Some functions get no generated arguments. The report lists each as **not generated**, with the reason:

- a generic function, or a method of a generic type, with a type parameter no built-in type meets, as one bounded by an interface of the program's own that no built-in type implements, or with a number parameter (2.9);
- a parameter whose values can't be generated, such as a record holding a `Shared`, unless its type has a `Sample` (11.3), or a type that holds something open (it implements `Drop`), such as an `AppWindow`, a `Frame`, a `FileWriter` or a program's own: only the functions that open it make one, so a made-up one would name nothing, and its `drop` would let go of what was never held;
- a capability with no fake yet (11.5);
- a C function (10.7), or a function a generated case found reaching C or raw memory (`alloc`, `*p`, 6.4): they run only in native code, and generated values are made in the interpreter. Such a function is checked by its examples and `test` blocks, which run in native code.

**Tests that reach C run in native code.** An `example` or a `test` block that reaches C or raw memory, directly or through the functions it calls, can't run in the interpreter. `kavach test` finds them as it runs them: each stops at its first C call. It then builds all of them as one native program, as `kavach build` builds (10.9), and runs each test in a process of its own, so a panic, or a crash inside C, stops only that test. Their results join the report in their places, with the same lines and the same counts:

```kavach
extern c "m" {
    fn erf(x: Float) -> Float
}

fn error_function(x: Float) -> Float
    example error_function(0.0) == 0.0     // checked in native code
{
    unsafe { erf(x) }
}

test "erf is odd" {
    assert error_function(-1.0).near(-error_function(1.0))
}
```

```
✓ error_function: example error_function(0.0) == 0.0
✓ test "erf is odd"
2 passed, 0 failed
```

- Native code has five of the fakes of 11.5 so far, each giving the same values as the interpreter's, from one shared implementation:
  - `Env`, for a `test` block given `with Env = fake` (11.8). It never reads a real variable.
  - `Clock`, for a `test` block given `with Clock = fake`, and for every `example`, whose clock is frozen at the same start (7.6). It starts at 2026-01-01 00:00 UTC, and `sleep`, `sleep_ns` and the rounds of `every` move it on at once. `time.local_zone()` is `UTC` (14.4).
  - `Fs`, for a `test` block given `with Fs = fake` (11.8): the interpreter's file system in memory, empty at the start and never full. Every file call goes to it: reading and writing whole files, `lines`, `chunks`, `map` (a copy of the part), `open`, `create_writer`, listing, folders, `info`, renaming, copying and removing. `watch` gives no changes, as the fake files change only by the test's own calls, and `app.dir` gives a path under `/fake/` and makes no folder (14.30). It never touches a real file.
  - `Net`, for a `test` block given `with Net = fake` (11.8): the interpreter's fake network. A `connect` or `connect_tls` fails with the same `NetError`, or reaches the same fake server, which answers what the test wrote once, with HTTP to an HTTP request; `listen`, `bind` and `connect_quic` fail. Nothing goes on the network.
  - `Random`, always, as in the interpreter: each test draws from the seed made from the run's seed and its name, and each task it spawns from a generator of its own (11.5), so a test gives the same numbers in both engines.

  A native test's output is captured, as the interpreter's is, but nothing else real may be reached. So a test that reaches C and uses any other capability but `Console`, directly or through calls, or that is given another with `with`, isn't run. The report lists it as **not run**, with the reason, and it doesn't fail `kavach test`: `needs the Window fake, which native code doesn't have yet`. A test that would reach the real `Env`, `Fs`, `Net` or clock isn't run either; the reason says to give it `with Env = fake`, `with Fs = fake`, `with Net = fake` or `with Clock = fake`. Nor is a test that calls `time.freeze` (14.4) yet.
- When native code can't be built here, because there is no linker or C compiler (10.9) or the native compiler doesn't support something the program uses yet, each of these tests is listed as **not run**, with why:

  ```
    not run: error_function: example error_function(0.0) == 0.0: reaches C or raw memory, and native code can't be built here: can't find the linker `cc`, …
  ```
- A native test that runs past sixty times `time_budget` is stopped, and fails (11.9).

When no generated input meets a function's `require`, its `example`s are what checks it. The report says "checked by its examples only", or warns when it has none.

## 11.3 Generated values

Every type gets a generator automatically. No code is needed.

| Type | Values always tried first, then random ones |
|---|---|
| `Int`, `Decimal` | `0`, `1`, `-1`, smallest, largest, values next to every number in a `require` |
| `Int8` … `UInt64`, `Int<bits: n>`, `UInt<bits: n>`, `Int<range: a..=b>` (2.1) | The same, each only when the type holds it: `Int<range: 1..=65535>` gets `1`, `65535` and values between, never `0` |
| `String` | `""`, one character, whitespace, non-Latin text (`"नमस्ते"`), very long |
| `[T]`, `Dict`, `Set` | empty, one item, many items, duplicates |
| `T?` | `none` and a value |
| Unions | every variant |
| Records | generated fields; values that break an `invariant` are never produced |

`require` and `invariant` guide generation. Simple conditions (`amount > 0`, `items.len() <= 10`) are used to generate valid values directly instead of throwing invalid ones away.

When the default generator can't produce good data, a type can make its own values by implementing the `Sample` interface from `std.test` (14.7). Whenever `kavach test` needs a value of the type, it calls `sample` with a `Gen`: random choices, seeded like the rest of the run, so the run can be repeated (11.9).

```kavach
type Email: Sample {
    value: String
    invariant value.contains("@")

    fn sample(gen: Gen) -> Email {
        Email(value: `{gen.word()}@{gen.pick(["example.com", "test.in"])}`)
    }
}
```

A value from `sample` that breaks an invariant is not used, and `sample` is called again. A `Gen` is not the `Random` capability (8.1): its choices belong to the test run, not to the real world, so `sample` needs no `uses`.

If Kavach can't find any value that satisfies a `require` after its budget, it reports which condition it could not meet and suggests adding a `Sample` or an `example`.

## 11.4 Shrinking and found cases

When a run fails, Kavach **shrinks** the input to the smallest one that still fails, then prints it:

```
✗ withdraw: ensure failed
    ensure result.balance == account.balance - amount
  smallest failing input:
    account = Account(owner: "", balance: 0.1)
    amount  = 0.2
  saved to tests/found/bank.kavf  (replayed on every run)
```

- Failing inputs are saved in `tests/found/`, one file per module (`tests/found/bank.kavf` for `bank.kav`). These files are **generated**: commit them, but never edit them by hand.
- `tests/found/` is the project's own (10.3). A file in no project (no `kavach.toml` in its folder or above it) saves no found cases, so trying out a lone file, or running a conformance test, leaves no files behind: `kavach test` prints each case under its failure instead, ready to paste into an `example`:

  ```
  kavach test tools/fee.kav     # saves nothing
  ```

  ```
    found case, not saved (no kavach.toml): fee(9223372036854775807)
  ```
- Each line is one call, with its arguments written the way Kavach code writes values, so the file is easy to read in a review:

  ```
  withdraw(Account(owner: "", balance: 0.1), 0.2)
  Account.deposit(Account(owner: "a", balance: 0), -1)
  ```
- Every run replays all found cases first, so a fixed bug stays fixed.
- A found case whose value breaks a type's `invariant` (7.3), written after the case was saved, can't be built by any program, so it is no case any more: the run takes it out of its file and says so (`dropped a saved case that breaks the invariant …`).
- `kavach test --keep` turns a found case into an `example` clause on the function, so it becomes visible documentation. It does this once the case passes (after the fix): the example says what the call gives now, `== value` or `fails error`, and the case leaves `tests/found/`. A case that still fails stays found, and `--keep` says why.

## 11.5 Capabilities are faked automatically

All side effects go through capabilities (chapter 8). Because of that, `kavach test` can replace every capability with a fake and **never** touches the real world.

| Capability | Automatic fake |
|---|---|
| Your own (`Payments`, `Email`, …) | Each call returns a generated success value **or** one of its declared errors, including `Denied` |
| `Fs` | In-memory file system |
| `Net` | Generated responses, timeouts and connection errors; no real network |
| `Clock` | A controlled clock that can jump forward; the machine's zone is `UTC` (14.4) |
| `Env` | Each variable generated, or not set |
| `Random` | Seeded, so every run can be repeated |
| `Console` | Captured output |
| `Ai` | `ask<T>` returns generated values of `T` (11.6); no model is called |
| `Window` | Windows in memory, with generated events that end in `Closed`, and generated desktop preferences; no window is shown |
| `Input` | No real keyboard, mouse or gamepad: their events come from the fake window, and pads are generated |
| `Keychain` | The system's secret store in memory, empty at the start of each case (14.30) |
| `System` | The machine's changes are only those the test scripts (14.25); the person's languages are `["en-US"]` and their region `US` (14.30); the system's fonts are `Noto Sans` and `Noto Sans Mono` at 10 points (14.31.2) |

The built-in fakes in detail:

- `Fs`: each case starts with an empty file system in memory. A file the case didn't write is decided the first time the case reaches it: missing (`NotFound`), or there with generated text; it stays that way for the rest of the case. Writes, appends, folders and removals happen in memory, and folders are made as needed. Like a real disk, the fake one can be full: for some paths, decided the first time the case writes there, every write fails with `Failed(path, "no space left on device")`, so code is tried on what it does when saving fails. It keeps the read-only and permission bits set on a file, which `info` reads back; `set_owner` fails with `Failed`, as on Windows; `symlink` makes a link in memory, which reads what its target holds. `uses Fs("./data")` still limits the paths (8.1).
- `Net`: nothing goes on the network. A `connect` or `connect_tls` either fails with a generated `NetError` (`Refused` or `TimedOut`) or reaches a fake server. The fake server takes what the case writes; a read gives a generated answer, then the end of the stream. A request that starts like HTTP (`GET /path HTTP/1.1`) gets an HTTP response with a generated status (200, 404 or 500) and body, so code built on `std.http` is tried on success and on failure. Every `listen` (`listen_tls` and `listen_quic` too), `bind` and `connect_quic` fails, so `net.free_port()` fails and `net.is_free(port)` gives `false`.
- `Env`: `env(name)` reads no real variable. Each name is decided the first time the case reads it: not set (the call fails), or set to generated text: empty, a word, a number, a URL or `true`. It stays that way for the rest of the case, and is a secret as a real one is (10.13). `cli.args()` gives `[]`.
- `Clock`: every case starts at 2026-01-01 00:00 UTC, and `sleep` moves the clock forward at once instead of waiting. A `test` block chooses its own moment with `time.freeze` ([14.4](14-standard-library/04-time.md#the-clock-in-tests)).
- `Random`: each `test` block and `example` draws from a seed made from the run's seed and its name, and each generated case from its arguments, so adding a test doesn't change another's numbers ([14.15](14-standard-library/15-random.md)). A task it spawns draws from a generator of its own, seeded with the next number of the task that spawned it, so what a task draws doesn't depend on the order tasks take turns in.
- `Window`: `window.open` shows nothing. It gives a window in memory of the size asked, at scale 1, on the main of two fake monitors: `window.monitors()` gives `Monitor(name: "Fake", x: 0, y: 0, width: 1920, height: 1080, scale: 1.0, main: true, work: (x: 0, y: 0, width: 1920, height: 1040), refresh_hz: 60.0)`, whose task bar takes 40 pixels at the bottom, then `Monitor(name: "Fake 2", x: 1920, y: 0, width: 2560, height: 1440, scale: 1.0, main: false, work: (x: 1920, y: 0, width: 2560, height: 1440), refresh_hz: 144.0)` on its right. What a setter sets, a getter reads back: `set_size` (kept within the window's smallest and largest size, as a system keeps it), `set_position` and `set_fullscreen` (the main monitor's size, then the size before). A `Resized` or `Moved` event follows each change, as on a real system, and `wake()` gives a `Woken`. `handle()` gives `system: ""`: there is no window for native code. `present` (14.22.5) accepts the pixels and drops them. The system's dialogs (14.30) show nothing: the person cancels, so they give `none`, or `false` for `confirm`. `app.keep_awake` (14.30) does nothing, `app.notify` shows nothing and succeeds, and `app.tray` shows nothing, and its `events` gets no clicks: it closes its channel at once.
- `window.preferences()` (14.22.4) never reads the machine. In a generated case it gives preferences chosen from the case: either theme, one of a few accents, high contrast and reduced motion on or off, a text scale of 1, 1.25, 1.5 or 2, a caret that blinks or doesn't, a wheel step of a page or a few lines, and a few double-click times and distances; they stay the same until a generated `PreferencesChanged`, which chooses new ones. Under `with Window = fake` (11.8) it gives the defaults: `Theme.Light`, the accent `(r: 0.0, g: 0.19, b: 0.66)`, `false`, `false`, `1.0`, and 530, 3, 500 and 4 for the caret, the wheel and the double click.
- The fake window's events are generated from the case: resizes (when it is resizable), focus, `Redraw`, moves, dropped files and `PreferencesChanged`, and after `listen_input()` keys, text, mouse moves, buttons, the wheel, touches and gamepad buttons. Each `events()` gives at least one, and `poll()` may give none. After 0 to 24 of them, decided from the case, `Closed` comes; after it, `events()` and `poll()` give `[]`, as a closed window's do. So a loop that ends on `Closed`, or on no events, always ends.
- Drawing (14.24): `gpu.screen(win)` on a fake window gives a screen whose frames go nowhere: `clear`, `draw` and `show` are accepted and dropped, though an index past the last vertex is still a panic. Canvases, textures and pipelines show nothing on the screen, so they are the real ones: a test draws into a canvas and reads its pixels back. `kavach test` writes the shaders of every pipeline the program makes, as `kavach run` does: in a function, a method or a `test` block alike. A machine with no GPU has no canvas: `gpu.canvas` fails with `Unavailable`.
- `Input`: no real keyboard, mouse or gamepad is read. Keys and the mouse come from the fake window. `input.pads()` gives no pad, or one generated pad, decided from the case; `rumble` does nothing.

What a case finds (files, errors) is decided from its arguments, so the same case finds the same world again when it is shrunk or replayed (11.4).

```kavach
fn save(note: String) -> String ! FsError uses Fs
    ensure result == note
{
    try fs.write_text("notes/today.txt", note)    // in memory, in a test
    try fs.read_text("notes/today.txt")
}
```

So **error paths get tested without you writing them.** If `refund` declares `! PaymentError`, every caller is run once where it returns `Declined` and once where it returns `Unavailable`.

A window's loop is tried the same way. Generated tests call `run_editor` with many event streams, and each ends:

```kavach
fn run_editor(title: String) -> Int ! WindowError uses Window, Input
    ensure result >= 0
{
    const win = try window.open(title, 800, 600)   // in memory, in a test
    win.listen_input()
    let keys = 0
    let open = true
    while open {
        for e in win.events() {
            match e {
                Event.Key(_, true) => {
                    keys += 1
                },
                Event.Closed => {
                    open = false
                },
                _ => {}
            }
        }
    }
    keys
}
```

To check what is drawn, draw into a canvas, which needs no window, and read it back. A function that takes a `Frame` draws into a window's frame and a canvas's alike:

```kavach
fn paint(frame: Frame) uses Window {
    frame.clear(1.0, 0.0, 0.0)
}

test "the background is red" uses Window {
    const canvas = try gpu.canvas(2, 2)
    const frame = try canvas.frame()
    paint(frame)
    frame.show()
    assert canvas.pixels()[0:4] == [255, 0, 0, 255]
}
```

To use a hand-written fake instead, provide it in a `test` block (11.8).

## 11.6 Agents are explored

*Not built yet* (Phase 2, 11.11): `kavach test` doesn't explore agents today. Their handlers are tested like other functions, with capability fakes (11.5).

For each agent, `kavach test` runs every handler many times while varying everything outside the agent's control:

- **Events:** handler parameters are generated (11.3).
- **AI answers:** `ask<T>` returns generated `T` values. `T` is a checked type (8.4), so this covers **every answer the model could give**, including unhelpful ones (an empty `reason`, `approve: true` on a suspicious note).
- **Approvals:** each approval is tried as approved, rejected and timed out.
- **Limits:** windowed limits are pushed to their edges, with the clock moved across window boundaries.

It checks that:

- no limit is ever exceeded,
- secret values never appear in the audit log, prompts or output,
- handlers never panic and keep their contracts,
- every capability call appears in the audit log.

The result is a short report, not a wall of test names:

```
RefundBot.request   2,000 scenarios   ✓
  ✓ Payments.refund never exceeded amount <= 10_000
  ✓ approval asked for every refund > 5_000
  ✓ no secret reached the audit log
  ! Email.send fails after a refund succeeded in 61 scenarios:
    the customer was refunded but not told. Is this intended?
```

The last line is a **finding**, not a failure: everything declared held, but Kavach shows a behaviour a reviewer should look at.

## 11.7 The test report

`kavach test` first runs the examples and `test` blocks, and counts them (`3 passed, 0 failed`); a file with none gets no such line. It ends with what it could and could not check (one function is `1 function`):

```
142 functions   138 ✓   1 ✗   3 weakly tested
weakly tested (no contract or example; only checked for panics):
  orders.kav:40   fn label(status: Status) -> String
never reached:
  billing.kav:88  BankError.Frozen is declared but never returned
```

*Not built yet:* the `never reached` part.

A function whose `example` fails counts as `✗` there, even when its generated cases pass (`✗ half: an example failed`), and the run fails, as with any other failure.

The goal is not a coverage percentage. The goal is that every **weakly tested** line is a conscious choice.

`kavach test --suggest` asks an AI model to propose `ensure` and `example` lines for weakly tested functions. Suggestions are shown for review and are **never written without the developer accepting them**.

## 11.8 Hand-written tests

Some behaviour is a story across many calls: sign up, place an order, refund it. For these, write a `test` block:

```kavach
use orders.{Order, total_paid}

test "total_paid counts only paid orders" {
    const list = [
        Order(id: 1, amount: 100, status: Status.Paid),
        Order(id: 2, amount: 50),
    ]
    assert total_paid(list) == 100
}
```

- `test` blocks live beside the code they test: in `orders.test.kav` next to `orders.kav`, or in the same file. A story across many modules goes in `tests/`. `test` blocks are left out of non-test builds.
- `orders.test.kav` is part of the module `orders`: it sees the module's private names, as code in `orders.kav` does, and needs no `use orders`. It is checked with the module, and counts as a file of its own for the length limit (12.1).
- A `name.test.kav` with no `name.kav` beside it is a compile error that says which module it should be named after.

```
src/
├── orders.kav
└── orders.test.kav      // test "total_paid counts only paid orders" { … }
```
- A `test` block is a function of its own for its tasks: those it spawned and left running are cancelled when it ends (9.2), so a server it started doesn't keep the run going.
- `return` ends a test early, and the test has passed: every `assert` before it held (a maintainer's choice, 2026-12-01, as in Go). So a test that can't run on this machine ends there: `const canvas = gpu.canvas(2, 2) catch _ => return` passes where there is no GPU. A `fail`, a failing `try` or a panic still fails it.
- `assert` shows both sides of a failed comparison (`==`, `!=`, `<`, `>`, `<=`, `>=`), each worked out once: `assertion failed: total == 10 (left: 9, right: 10)`. Other conditions show their text.
- Computed floats are compared with `try test.assert_close(got, want)` (`use std.test`), not `==`: it fails with a `NotClose` naming both values and their difference, by the one rule of close floats (14.7). `assert_all_close` compares lists of floats, and `tensor.assert_close` tensors (14.33).
- Tests run with no capabilities unless given some: `test "fetch" uses Net { … }`. Reaching a capability without it, directly or through a function, is a compile error. The console, the clock and random numbers are always there: a test run captures the output, can freeze the clock (14.4) and seeds the numbers.
- A test can provide its own capability implementations: `test "refund flow" with Payments = FakePayments() { … }`.
- A test given `Fs`, `Net`, `Env` or `Clock` reaches the real one. To get the automatic fake of 11.5 instead, write `with Fs = fake`: an empty file system in memory, never full, so nothing the test writes reaches the disk; `with Net = fake`, `with Env = fake` and `with Clock = fake` likewise.
- A test never reaches the machine's devices: one given `Clipboard`, `Window`, `Input`, `Serial`, `Audio`, `Microphone` or `Keychain` always gets its fake, as if it said `with Window = fake` (a maintainer chose this, 2026-12-09: until then `Window` and `Input` were real unless faked, and only `Clipboard` was always faked, by 14.17). A test block can't ask for a real device: only `Ai` takes `real`, and real devices are tried only by running a program. The clipboard is the fake of 14.17, empty at the start. Windows are in memory and get no events: `events()` gives `[]`; dialogs cancel, `app.keep_awake` does nothing, `app.notify` shows nothing, and a tray icon shows nothing and hears no clicks (14.30). There are no pads. No serial port is connected: `devices.serial_ports()` gives `[]`, and `open_serial` fails with `NotFound`. There is no sound device: `play`, `voice`, `stream`, `listen` and `record` fail with `AudioError.Unavailable`, while sounds are made and read as usual. The secret store is in memory and empty at the start (14.30). Writing `with Window = fake` or `with Input = fake` changes nothing, but `fake(events: [...])` still scripts the events, and `fake(tray: [...])` the tray's clicks.
- `ask` (8.4) is the other way round: in a `test` block it gets the generated answers of 11.6, as in a generated case, so a test never calls a model by chance. A test that means to call the real model says so with `with Ai = real`. Only `Ai` takes `real`.
- A test chooses its window's events with `with Window = fake(events: [...])`, a list of `Event`s. The first window the test opens gets them in order, one at each `events()` or `poll()`, after the events the window's own changes give (`Resized` after `set_size`). Keys, the mouse and the other input events come only after `listen_input()`, as on a real window: one the script reaches before it is lost. After the last, `events()` gives `[]`. `with System = fake(events: [...])`, a list of `SystemEvent`s, gives them to `system.events` in order, then closes its channel ([14.25](14-standard-library/25-system.md#events)). `with Window = fake(tray: [...])`, a list of `TrayEvent`s, gives them to the `events` of the first tray icon the test shows, in order, then closes its channel (14.30); `events:` and `tray:` may be given together. Only `Window`'s and `System`'s fakes take arguments.

```kavach
test "reports go to an in-memory disk" uses Fs with Fs = fake {
    try fs.write_text("out/report.txt", "total 3")
    assert (try fs.read_text("out/report.txt")) == "total 3"
}

test "the editor counts keys pressed" uses Window, Input with Window = fake(events: [Event.Key(key: "KeyA", down: true), Event.Key(key: "KeyA", down: false), Event.Closed]) {
    assert (try run_editor("Editor")) == 1      // `run_editor` of 11.5
}
```

## 11.9 Running tests

| Command | Does |
|---|---|
| `kavach test` | Replay found cases, run examples, generate tests, run `test` blocks |
| `kavach test --deep` | Many more generated cases; for CI at night or before a release |
| `kavach test --seed 4211` | Repeat an exact run |
| `kavach test --changed` | Only what is affected by uncommitted changes (12.3) |

A test or an `example` that runs past sixty times `time_budget` (a minute by default) is stopped, and `kavach test` names it and fails, so one waiting for something that never comes can't hang the run. A generated case stopped there, as on a slow machine before its budget of work runs out, is too slow for the budget, as above, and the run goes on.

Under `kavach test` (generated cases, examples and `test` blocks, in both engines), `std.tensor`'s making functions ask for at most 1 GB, not the machine's memory (5.10): a bigger shape fails with a `MemoryError` at once, and a generated case is then too big for one go, as above.

After its results, `kavach test` names what no person has checked: each function with no `ensure` or `example` ("weakly tested": only checked for panics; a `require` limits its inputs but checks no result), and each module with nothing written to check it, no `example`, `ensure`, `invariant` or `test` block in it or in its `name.test.kav` (11.8). Generated tests still try such code, but only for panics; the list says where a person should look first.

```
weakly tested (no contract or example; only checked for panics):
  src/orders.kav:14   note
nothing checked by hand (no example, ensure, invariant or test) in:
  src/billing/invoice.kav
```

Every run prints its seed, on a line of its own before the generated tests' results: `seed 4211`. The same seed and the same code always give the same result. So the time budget is counted in work done (loop rounds and calls, a lambda's too, scaled from `time_budget`), not in seconds, which would vary between machines.

A generated case past its time budget is listed, not failed (11.2), and counted in the summary:

```
! count_to: too slow for the budget (11.9): count_to(-1)
1 function   0 ✓   0 ✗   1 too slow   0 weakly tested
```

```toml
[test]
cases = 200              # generated cases per function (default 200)
deep_cases = 10_000      # with --deep
time_budget = "1s"       # per function call
```

## 11.10 Crashes: found, explained, fixed

Kavach has no exceptions (decision [0007](../decisions/0007-errors-as-values.md)). A crash is a **panic** (5.6), and a panic is always a bug. When a generated scenario panics, `kavach test` does not stop at "it crashed". It shows the smallest input that causes it and **suggests concrete fixes**, each with when to choose it:

```
✗ average: panicked (division by zero)
    stats.kav:14   total / items.len()
  smallest failing input: items = []

  How to fix (pick one):
    1. Return an error. Change the signature to `-> Int ! StatsError` and add:
         if items.is_empty() { fail StatsError.EmptyList }
       Choose this if an empty list can come from users, files, the network or AI.
    2. Forbid it. Add: require not items.is_empty()
       Choose this if an empty list here is always a bug in the calling code.
    3. Use a default. Add: if items.is_empty() { return 0 }
       Choose this if 0 is a correct answer for an empty list.

  Apply one: kavach fix stats.kav:14 --option 1   (or the editor's quick fix)
```

*Not built yet:* the `Apply one:` line, and `kavach fix file:line --option N`, which applies one suggestion.

Fixes are **never applied automatically**. The developer picks one, because only they know what the input means.

### The rule behind the suggestions

| If the bad value can come from… | Then… | Because |
|---|---|---|
| Outside: users, files, network, AI answers | **return an error** (`! E`, `fail`) | It will happen in production; callers must handle it, and the compiler makes them |
| Only from a bug in our own code | **add a `require`** | The caller has the bug; the contract points to it |
| Nowhere, if a safe default exists | **use the default** | No error to handle at all |

### Suggestions for each kind of crash

| Crash | Suggested fixes |
|---|---|
| Index out of range: `list[i]` | `list.get(i)` with `??` or `if let`; or `require i < list.len()` |
| `.unwrap()` on `none` | `if let`, `match`, or `?? default`; or return an error |
| Integer overflow | A `require` that bounds the inputs; a wider type, when there is one (`Int` for `Int32` and the smaller types); the checked method of the operator that overflowed (`a.checked_mul(b)` for `a * b`), which returns `none` on overflow. The message and the input shown are the smallest failing input's |
| Division by zero | `require divisor != 0`; or return an error; or a default |
| A called function's `require` failed | Copy that `require` onto this function, or check the value before the call |
| Time budget exceeded | Show the loop or recursion that did not end, and the input that caused it |
| Explicit `panic("…")` | Turn it into an error variant if the situation can happen in production |

### Finding crash points before running

*Not built yet* (Phase 3, 11.11): `kavach audit --panics` lists every place in the code that **can** panic: indexing, `.unwrap()`, division, explicit `panic`, and calls to functions with a `require`. For each one it shows whether generated tests or a contract shows it is safe:

```
stats.kav:14    total / items.len()     ✗ crashes for items = []
orders.kav:31   orders[0]               ✓ safe: require not orders.is_empty()
report.kav:9    config.unwrap()         ? never reached by generated tests
```

A team can require zero `✗` lines before a release.

### In production

If a crash still reaches production, it stays contained: a panic stops only the task it happened in (5.6). An agent handler that panics is logged in the audit log, and the agent keeps serving other requests. The panic message includes the inputs, so the case can be added as a found case (11.4) and the bug fixed for good.

## 11.11 When each part arrives

| Phase | Testing features |
|---|---|
| 1 | `example`, generated values, contract checking, shrinking, found cases, crash fix suggestions, `test` blocks |
| 2 | Automatic capability fakes, agent exploration, `ask<T>` generation |
| 3 | Test report with weak spots, `--suggest`, `--changed`, `audit --panics` |

## Open questions

- Should `kavach test` also mutate function bodies to find contracts that are too weak to catch bugs (mutation testing)?
- How a `test` block scripts specific AI answers and approval decisions, e.g. `with ask<RefundDecision> = [...]`.
- Default `cases` per function: is 200 the right balance between speed and confidence?
- For a maintainer's review (11.5, 11.8, chosen 2026-11-30): the `Window` and `Input` fakes. A fake window's generated events end with `Closed` after 0 to 24 events, and none come after it, so window loops end; a program that ignores `Closed` loops until its time budget. Frames drawn to a fake window are dropped, not kept: pictures are checked by drawing into a canvas, which stays the real GPU's, as it shows nothing. A `test` block gets the real windows unless it says `with Window = fake`, as for `Fs`. Scripted events go to the first window opened, one a call; input events before `listen_input()` are lost, as on a real window. Dialogs under the fake are cancelled. `win.title()` and `win.cursor()` (14.22, 14.22.3) check what was set, on the fake as on a real window. Values of a type that holds something open (it implements `Drop`, the program's own types too, chosen 2026-11-30) are not generated (11.2), so a function taking a `Frame` or an `AppWindow` is checked by `test` blocks (an `example` can't make one whose `drop` needs a capability).
- For a maintainer's review (11.2, built 2026-11-30): tests that reach C are found by running them. Each stops at its first C call in the interpreter, then runs again from its start in native code, so a test that reaches C only on some paths is found only when it takes one. Each native test is a process of its own: a crash inside C can't be caught inside the program, and a process keeps it to its test. The program is built as `kavach build` builds, with the same backend. Native code has the `Env`, `Clock` and `Random` fakes (built 2026-12-05), `Fs` (built 2026-12-06, the same disk in memory as the interpreter's) and `Net` (built 2026-12-06, the same fake server) so far, so any other capability but `Console` keeps a test from running there. Generated cases for a function that reaches C are still not made: generated values live in the interpreter, and shrinking would build the program again for each try.
- Found cases of a file in no project (11.4, chosen 2026-11-22, for a maintainer's review): saved beside the file, as Rust's proptest saves its regressions beside the source, rather than not saved at all. Conformance tests are no exception; their runner checks them in memory and saves nothing.
