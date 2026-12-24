# 11.8 Hand-written tests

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
- A test in `tests/` names the modules of `src/` as they name each other: `use orders.{Order, total_paid}`. In a library, `use shapes` names its root, as in its modules.
- A file in `tests/` is no module itself: nothing can `use` it, so it may have any name (`tests/refund-twice.kav`), and it has no `main`. Only `kavach test`, and a command given the file itself, as `kavach check tests/refund-twice.kav`, read it.
- A test's name is text in quotes or backticks, shown in the report as it is written: a `{…}` in it is not filled in.
- A `test` block is a function of its own for its tasks: those it spawned and left running are cancelled when it ends (9.2), so a server it started doesn't keep the run going.
- `return` ends a test early, and the test has passed: every `assert` before it held (a maintainer's choice, 2026-12-01, as in Go). So a test that can't run on this machine ends there: `const canvas = gpu.canvas(2, 2) catch _ => return` passes where there is no GPU. A `fail`, a failing `try` or a panic still fails it.
- `assert` shows both sides of a failed comparison (`==`, `!=`, `<`, `>`, `<=`, `>=`), each worked out once: `assertion failed: total == 10 (left: 9, right: 10)`. A side made from a secret (8.7) shows as `<secret>`. Other conditions show their text.
- A failed test shows where it failed, as a panic under `kavach run` does (5.6): the line that panicked, then each call in the program that led there, innermost first:

  ```
  ✗ test "totals"
      panic: assertion failed: total == 10 (left: 9, right: 10)
        at shop.kav:42
  ```
- Computed floats are compared with `try test.assert_close(got, want)` (`use std.test`), not `==`: it fails with a `NotClose` naming both values and their difference, by the one rule of close floats (14.7). `assert_all_close` compares lists of floats, and `tensor.assert_close` tensors (14.33).
- Tests run with no capabilities unless given some: `test "fetch" uses Net { … }`. Reaching a capability without it, directly or through a function, is a compile error. The console, the clock and random numbers are always there: a test run captures the output, can freeze the clock (14.4) and seeds the numbers.
- A test can provide its own capability implementations: `test "refund flow" with Payments = FakePayments() { … }`. The value implements the capability (8.2), and answers its calls in the test and in the tasks it spawns, outside an agent, and in each agent whose `start` leaves the capability out (below). A capability's own body (8.2) never runs in a test: an agent started without an implementation, in a test that gives none, has that call refused. An agent a test starts keeps no state and no journal (8.5), and writes no audit log (8.6). It is for a capability the program declares; a built-in one takes `fake`, next. Several are worked out in the order written, before the test's body. A test that runs in native code (11.2) gives them too.
- **A fake of one method** is a lambda ([decision 0317](../../decisions/0317-a-tests-fake-of-one-method.md)): `test "refund flow" with Payments.refund = (order_id, amount) => Receipt(id: "r1") { … }`. Its parameters take the method's types, as the capability's module names them: for a capability of another module, the test's module needn't name them (10.2). A capability may be named through its module, `with pay.Payments.refund = …` or, whole, `with pay.Payments = FakePayments()` (10.2): then it is that module's. Named alone, a fake of methods takes the test's module's own capability of that name, else the one a `use` brings in, else the only one; when several modules declare it and none of these picks one, it is a compile error that asks for the module: `` `Payments` is declared in `pay` and `shop`: name it through its module, `with pay.Payments.refund = …` (spec 11.8) ``. One test may give two capabilities of one name from two modules, `with pay.Payments.refund = …, shop.Payments = Till()`: each call reaches its own module's. A body that reaches one the test doesn't give is the usual compile error, naming it through its module: ``this test uses shop.Payments.charge, but a test runs with no capabilities unless given some: write `uses shop.Payments` after its name, or give it a fake with `with` (spec 11.8)``. Like every `with` it is worked out before the body, so it sees module constants, not the body's variables. A test may fake several methods, of one capability or more: `with Payments.refund = …, Payments.charge = …`. A call of a method it doesn't fake panics: ``Payments.charge has no fake in this test: give it one, `with Payments.charge = …` (spec 11.8)``. Faking the methods of a capability the test also gives whole, a value that isn't a lambda, and a lambda with another number of parameters are compile errors. A fake that counts its calls or keeps state is a type, as above.
- **An agent a test starts gets the test's implementations** of the capabilities its `start` leaves out, whole or faked by method, so `Bot.start()` is enough. A `start` in the test's body may leave out such a capability even when it has no bodies (8.8). An implementation given to `start` wins.

  ```kavach
  test "a big refund needs finance" with Payments.refund = (order_id, amount) => Receipt(id: `r{order_id}`) approvals: [yes] {
      const bot = Bot.start()
      assert (try bot.refund(7, 80)).id == "r7"
  }
  ```
- A test given `Fs`, `Net` or `Clock` reaches the real one. To get the automatic fake of 11.5 instead, write `with Fs = fake`: an empty file system in memory, never full, so nothing the test writes reaches the disk; `with Net = fake` and `with Clock = fake` likewise.
- One `with` gives several capabilities, separated by commas: `test "the shop opens" uses Fs, Env with Fs = fake, Env = fake(vars: {"PORT": "3000"}) { … }`.
- A test's environment is empty, so a key on a person's machine never reaches a test by chance, and the test gives the same result everywhere (a maintainer chose this, 2026-12-16: until then a test read the real one). `env(name)` (10.13) finds only the variables given on the command line, `kavach test --env PORT=8080`; `.env` files and `[env.vars]` aren't read. Any other fails, and the error says why: ``environment variable `PORT` is not set: a test's environment is empty. Set it for this test with `with Env = fake(vars: {"PORT": "…"})` after the test's `uses`, fill it with `kavach test --env PORT=…`, or write `with Env = real` to read the real one (spec 11.8)``. With `with Env = real` the test reads the real environment, as a running program does, with no flag needed. `with Env = fake` gives the generated variables of 11.5.
- A test sets its own variables with `with Env = fake(vars: {"PORT": "3000"})`, a `{String: String}`, worked out before the test's body (a maintainer decided this, 2026-12-16). They are added to the test's empty environment, for this test only. **A variable the test sets wins over `kavach test --env`**, as the test checks what it wrote; `--env` still gives the variables it doesn't name. A name no variable can have (10.13) is a panic. The values are secrets when `env` reads them, as real ones are, so use made-up ones.

```kavach
test "with no port given, the shop uses 80" uses Env {
    assert port() == 80                       // nothing is set, on every machine
}

test "the port comes from the environment" uses Env with Env = fake(vars: {"PORT": "3000"}) {
    assert port() == 3000                     // also under `kavach test --env PORT=8080`
}

test "this machine names its region" uses Env with Env = real {
    assert (try env("REGION")) != ""          // the real variable
}
```

- A test never reaches the machine's devices: one given `Clipboard`, `Window`, `Input`, `Serial`, `Audio`, `Microphone` or `Keychain` always gets its fake, as if it said `with Window = fake` (a maintainer chose this, 2026-12-09: until then `Window` and `Input` were real unless faked, and only `Clipboard` was always faked, by 14.17). A test block can't ask for a real device: only `Ai` and `Env` take `real`, and real devices are tried only by running a program. The clipboard is the fake of 14.17, empty at the start. Windows are in memory and get no events: `events()` gives `[]`; dialogs cancel, `app.keep_awake` does nothing, `app.notify` shows nothing, and a tray icon shows nothing and hears no clicks (14.30). `win.start_drag()` and `win.start_resize()` do nothing, and a window opened with `position:` is there. There are no pads, but those the scripted pad events connect (below). No serial port is connected: `devices.serial_ports()` gives `[]`, and `open_serial` fails with `NotFound`. There is no sound device: `play`, `voice`, `stream`, `listen` and `record` fail with `AudioError.Unavailable`, while sounds are made and read as usual. The secret store is in memory and empty at the start (14.30). Writing `with Window = fake` or `with Input = fake` changes nothing, but `fake(events: [...])` or `fake(frames: [...])` still scripts the events, and `fake(tray: [...])` the tray's clicks.
- `ask` (8.4) is the other way round: in a `test` block it gets the generated answers of 11.6, as in a generated case, so a test never calls a model by chance. A test that means to call the real model says so with `with Ai = real`. Only `Ai` and `Env` take `real`.
- A test with `with Ai = real` costs money, so it runs only under `kavach test --real-ai` (a maintainer decided this, 2026-12-15). Without the flag it is skipped, and nothing in it runs. The report names the flag: `skipped: test "a real refund": it asks a real model; run it with kavach test --real-ai`. A skipped test neither passed nor failed: the count says `3 passed, 0 failed, 1 skipped`, and the exit code ignores it. `--test "name"` (10.9) needs the flag too.
- A test scripts its model's answers with `with Ai = fake(answers: [...])`. Each `ask` takes the next answer, in order, and so does each `ai.ask_full`, whose `value` it is (8.4). An `ask` in a task the test spawns takes its answer from the same list. An answer must be a valid `T` of its `ask`, checked as a model's answer is (8.4): one that isn't is a panic that names the answer and the type. An `AiError` value as an answer makes that `ask` fail with it. An `ask` after the last answer is a panic: `the test's scripted answers ran out (2 given)` (for a maintainer's review). The answers may be of different types, one for each `ask`.
- A test answers its agents' approval requests (8.3) with `approvals: [yes, no]`, written last, right before its body (a maintainer's choice, 2026-12-10). Each request takes the next answer, in order, as each `ask` takes the next of `fake(answers:)`: `yes` approves it, and `no` rejects it, so the call is refused with `Denied`, `not approved by finance (amount > 50)`. A call that needs two roles (8.3) takes two answers. A request after the last answer is a panic, `the test's scripted approvals ran out (2 given)`, and the test fails even when the agent's handler is caught. So does a test that ends with answers left: `the test used 1 of its 2 scripted approvals`. Without `approvals:`, a request is answered as 8.3 says, with no one to ask.
- A test chooses its window's events with `with Window = fake(events: [...])`, a list of `Event`s. The first window the test opens gets them in order, one at each `events()` or `poll()`, after the events the window's own changes give (`Resized` after `set_size`). Keys, the mouse and the other input events come only after `listen_input()`, as on a real window: one the script reaches before it is lost. After the last, `events()` gives `[]`.
- Several events in one frame, as a game loop sees several mouse motions between two frames, are scripted with `with Window = fake(frames: [...])`, a list of frames, each a list of `Event`s: each `events()` or `poll()` gives the next frame's events together. An empty frame `[]` is a frame in which nothing happened: that call gives `[]`. A frame whose events were all input lost before `listen_input()` gives way to the next, as a lost event does with `events:`, so `events: [a, b]` is `frames: [[a], [b]]`. A fake `Window` takes `events:` or `frames:`, not both ([decision 0238](../../decisions/0238-scripting-frames-and-pads.md)).
- The pads `input.pads()` gives (14.26) follow the scripted pad events, as a system's pads follow what happens to them: `PadConnected` connects a pad with its name and nothing held, `PadButton` holds or lets go of a button, `PadAxis` moves a stick or a trigger, and `PadGone` takes the pad away. A button or axis of a pad not connected connects it, with the name `""`, as on a system that missed the connection. Every pad event the script reaches moves the pads, even one lost before `listen_input()`: the pad moved whether or not a window listened. A trigger's button and its axis are separate events, so a test that presses a trigger far scripts both, as a system sends both. A scripted pad has no gyroscope: `gyro` is `none`.

```kavach
test "two mouse moves in one frame, then a pad's jump" uses Window, Input with Window = fake(frames: [[Event.MouseMoved(x: 1.0, y: 1.0), Event.MouseMoved(x: 5.0, y: 2.0)], [Event.PadConnected(pad: 0, name: "Pad"), Event.PadButton(pad: 0, button: "South", down: true)]]) {
    const win = try window.open("Game", 800, 600)
    win.listen_input()
    assert win.poll().len() == 2
    assert win.poll().len() == 2
    assert input.pads()[0].is_down("South")
}
```

- `with System = fake(events: [...])`, a list of `SystemEvent`s, gives them to `system.events` in order, then closes its channel ([14.25](../14-standard-library/25-system.md#events)). `with Window = fake(tray: [...])`, a list of `TrayEvent`s, gives them to the `events` of the first tray icon the test shows, in order, then closes its channel (14.30); `events:` or `frames:`, and `tray:`, may be given together. Only `Window`'s, `System`'s, `Ai`'s and `Env`'s fakes take arguments.

```kavach
test "reports go to an in-memory disk" uses Fs with Fs = fake {
    try fs.write_text("out/report.txt", "total 3")
    assert (try fs.read_text("out/report.txt")) == "total 3"
}

test "the editor counts keys pressed" uses Window, Input with Window = fake(events: [Event.Key(key: "KeyA", down: true), Event.Key(key: "KeyA", down: false), Event.Closed]) {
    assert (try run_editor("Editor")) == 1      // `run_editor` of 11.5
}

test "a refund is turned down" uses Ai with Ai = fake(answers: [RefundDecision(approve: false, reason: "no receipt"), AiError.Overloaded(message: "busy")]) {
    assert (try ask<RefundDecision>("Refund order 7?")).approve == false
    const busy = ask<RefundDecision>("And order 8?") catch _ => RefundDecision(approve: true, reason: "failed")
    assert busy.reason == "failed"
}

test "a big refund needs finance" uses Payments approvals: [yes, no] {
    const bot = Bot.start(Payments: FakePayments())    // `approve Payments.refund when amount > 50 by "finance"`
    assert (try bot.refund(7, 80)).id == "r7"           // approved
    const refused = bot.refund(8, 90) catch _ => Receipt(id: "refused")
    assert refused.id == "refused"                      // rejected: `Denied`
}
```
