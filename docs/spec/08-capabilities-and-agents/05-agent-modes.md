# 8.5 Agent modes: earning trust step by step

Each agent runs in one mode, set in its `settings`. A company can adopt Kavach without trusting it on day one.

An agent's settings are an `AgentSettings` value from `std.ai`, written in the agent after its `model` ([decision 0060](../../decisions/0060-agent-settings-are-chosen-in-code.md)). As with `model`, a function with no parameters shares one between agents, and `with { … }` changes fields for one agent (2.4):

```kavach
fn standard() -> AgentSettings {
    AgentSettings(audit: Audit(format: AuditFormat.JsonLines))
}

agent RefundBot {
    model careful()
    settings standard() with { mode: AgentMode.Observe }
    can Payments.refund
    …
}
```

```kavach
type AgentSettings {
    mode?: AgentMode       // none: Enforce; Observe, Suggest or Enforce
    audit?: Audit          // none: no audit log; an `Audit` turns it on (8.6)
    state?: Bool           // none: true in a project; limit totals, kept across restarts
    journal?: Bool         // none: true in a project; handlers resumed after a crash (below)
    folder?: String        // none: `agents/<Name>/` beside `kavach.toml`; where the agent's files go
    asks_under_way?: UnderWay  // none: Average; how `tokens` counts `ask`s waiting for their answer (8.3)
}

type UnderWay = Average | Largest | NotCounted

type Audit {
    file?: String          // none: "audit.log", in the agent's folder
    format?: AuditFormat   // none: Text; JsonLines: one JSON object per entry
    otlp?: Bool            // none: false; true: each entry to the `[log.otlp]` collector too
    signing_key_env?: String  // none: unsigned; the variable holding the Ed25519 key that signs each record
}
```

- What survives a restart is on unless the settings say otherwise: in a project, every agent keeps its state (`state.json`) and its journal (`journal`) in its folder, `agents/<Name>/` beside `kavach.toml`. The project's `.gitignore` from `kavach new` leaves that folder out. The audit log is off until the settings turn it on.
- `[agents] folder = "…"` in `kavach.toml` moves every agent's folder (`<folder>/<Name>/`), and an agent's own `folder` moves its own; paths are relative to the folder of `kavach.toml`. A program with no `kavach.toml` keeps no state and no journal unless its settings name a `folder`.
- `kavach test` and `kavach run --dry-run` keep no state and no journal, so a test starts fresh every time, and a simulated result is never replayed by a real run.
- The settings are worked out when the program is built, like `model`; a field the record doesn't have is a compile error. `[agents.<Name>]` in `kavach.toml` is an error that says where each of its keys went.

### Durable handlers

A handler can stop half way: the program crashes, or the machine restarts. With its journal on (the default in a project), nothing is lost and nothing happens twice ([decision 0025](../../decisions/0025-agents-resume-by-replaying-a-journal.md)). So a handler must be safe to run again from its start: it reaches the world only through capabilities, whose outcomes the journal replays.

The journal records each event a handler gets, with its arguments, then the outcome of each capability call it makes (and each `ask`), then that the handler returned. When the agent starts again (`RefundBot.start(…)`), every event that never returned runs again from the beginning, before `start` returns. A call already in the journal gives its recorded outcome without running, so a refund is not paid twice; the first call that isn't there runs for real, and so does the rest. This works because a handler reaches the world only through capabilities: everything else it does is decided by its arguments and those outcomes. If the handler makes a different call than the journal recorded (the program changed), the event stops with a panic: `` the journal of event #3 recorded `Payments.refund` here, but the handler now calls `Email.send` ``. An argument or outcome the journal holds is read back as its type now, with every limit the type carries (2.1); one that no longer fits, as a `5000` where the parameter is now a `UInt<bits: 12>`, stops the event with a panic: `the journal holds a value of another type`. Several events can be under way at once, each in its own task (one waits for a person while another runs): each call goes to the journal under the event that made it, and so does a call from a task spawned in its handler.

Time is replayed too ([decision 0062](../../decisions/0062-crashes-restarts-and-clocks.md)). A durable handler's clock reads (`time.now_ms()`, `today()`, `now()`) are journaled like outcomes, so a run after a crash sees the same time and makes the same calls. The machine's zone, which `today()` uses, is read again (an open question in 14.4). A wait (`sleep`, `every`, a timeout) records when it ends, as a moment in UTC, so after a restart it waits only for what is left:

```kavach
on remind(order_id: Int, email: String) ! Error {
    try Email.send(email, `Your order {order_id} ships soon.`)
    time.sleep(1.days)            // a crash an hour in: after the restart, 23 hours more
    try Email.send(email, `Your order {order_id} has shipped.`)
}
```

A call the crash cut off, before its outcome was journaled, runs again: a call runs at least once and may run twice. Each call in a durable handler carries an idempotency key, the same in the run after a crash and no other call's, so the service it reaches can drop the repeat; its implementation reads it with `agents.call_key()` (14.16). What an implementation does, its own capability calls too, isn't journaled: the outcome of the handler's call is. Limits count a call when it starts, so a crash can't leave it uncounted. The journal holds arguments and outcomes as they are, secret ones too, so it needs the same care as other secrets: it is state, not a log. When the agent starts, the events that ended are dropped from it, so it stays small. A journal that can't be written (a full disk) stops the program with a panic, `the journal agents/RefundBot/journal can't be written: ` and the system's reason, as a database stops when its log fails: going on would break the promise.

The state file holds each limit's calls inside its window, so totals such as `sum(amount) <= 50_000 per day` hold across restarts; the runtime writes it after every call that counts. With `state: false`, totals last only while the program runs. An approval in a durable handler waits across restarts (8.3).

**A program that ends with events unfinished says so** on standard error, one line for each agent: `RefundBot stopped with 1 event unfinished: it goes on when the agent starts again (spec 8.5)`. Such an event may wait for a person, or have its answer but not have made the approved call yet. So a program whose agent should finish its work keeps running: it waits for the send, or for a server's loop. A program that is killed or crashes can't say it.

**`bot.wait()` waits for those events** ([decision 0318](../../decisions/0318-waiting-for-an-agents-events.md)). It gives back once every event that `start` went on with after a restart has ended: its handler returned, failed or panicked. Their outcomes are in the audit log (8.6). It gives nothing and can't fail. Events the program sends aren't counted, as their senders wait for them, and with none left it gives back at once:

```kavach
fn main() ! Error {
    const bot = RefundBot.start()       // goes on with the events of the last run
    bot.wait()                          // until each has made its approved call or been refused
}
```

- It waits as long as the events do, up to each request's deadline (8.3). `bot.wait().timeout(1.hours)` gives it less (9.6).
- Called in a handler of the same agent, it waits for the other events, not its own.
- `wait` is the running agent's own method, so a handler named `wait` is a compile error.

**An event that never finishes is set aside** ([decision 0073](../../decisions/0073-durable-agents-across-restarts.md)). Each start of an unfinished event is written to the journal. An event that started 3 times without returning (each time the program panicked or crashed in it) would only stop the agent again, so the next start moves it out: its lines go from the journal to `set-aside` in the agent's folder, the audit log says `set aside: event #17 of request (started 3 times without finishing)`, and the agent starts with the rest. A person can read the event there, fix the program and send it again. It is what message queues call a dead-letter queue.

**Calls in tasks** ([decision 0312](../../decisions/0312-an-events-calls-have-numbers.md)). Until a handler starts its first task, its calls are numbered 1, 2, 3 and made again in that order. Tasks can run in another order the next time, so from the first task on a call's number is its content: the method, its arguments, and a count among equal calls of the event. So a call gets the outcome of the same request, or none, and one the crash cut off is made again under the same number.

```kavach
on pay_both(a: Int, b: Int) -> (String, String) ! Error {
    const x = spawn Payments.refund(a)
    const y = spawn Payments.refund(b)      // ends first, then the program stops
    (try x.wait(), try y.wait())            // after the restart: only `a` is refunded again
}
```

- **The arguments must be the same in the second run.** A task that puts a random value or a file's text into an argument may ask for something else. (A clock reading is journaled.) The event then stops with a panic, as when the program changed, and no call is made: ``event #1 can't go on: `Payments.refund` is called with other arguments than before the stop, so the call could be made twice. …``. It stays unfinished although the task's error is caught. Make random values and read files before the first task, or in the code that sends the event.
- **Workers that share work through a channel** can get other pieces in the second run. Each call still gets the outcome of its own request. Sometimes Kavach can't tell this from changed arguments: then the event stops in the same way, and nothing is made twice.
- **Outcomes nobody asked for** are reported when the event ends, on standard error and in the audit log, with the calls' names: the event did something else after the stop, so check what was done.
- **A time limit** (`.timeout(d)`, `within d`, 9.6) that passed has passed in the second run too, and one that didn't hasn't: what was stopped isn't run again. Limits and clock reads are read back by the task and the place in it. So when tasks share work through a channel and also use time limits, a limit's result can be read at another piece of work. No call is doubled or mixed up by it.
- A journal of Kavach 1.0.0 has no such numbers: an unfinished event whose tasks made calls is set aside at the next start, and Kavach says so. The same happens when an event's line in the journal was damaged.

**Events sent to another agent** ([decision 0314](../../decisions/0314-an-agents-send-finds-its-event-again.md)). A handler can send an event to another agent. The send has a number, as a call has, and the other agent's journal keeps it with the event. So after a restart the same send finds its event, and the other agent doesn't handle a second one:

```kavach
on close(order_id: Int) ! Error {
    const receipt = try clerk().refund(order_id)   // the program stops after this
    try Email.send("anna@example.com", receipt)    // after the restart: the same receipt, refunded once
}
```

- **The event ended:** its handler runs again from its own journal, so each call gives its recorded outcome and nothing is done twice. The send gives the same value, or the same error. When the handler had panicked, the send fails with the same text.
- **It didn't end:** it goes on from where it stopped, and the send waits for it. It may wait for a person.
- **It was set aside, has other arguments or another handler, or its journal was deleted:** the sender's event stops with a panic that says so, as nobody can tell how the send ended. It stays unfinished. So does an event that began with Kavach 1.0.1 or older and sends an event, as that version didn't note its sends.
- **An agent with no journal** (`journal: false`) can't find its event. A send to it that ended stops the sender's event after a restart, and one that the stop cut off is made again. A send between two programs is a call of a capability, such as an HTTP request: it runs at least once, so pass `agents.call_key()` with it.
- The other agent keeps an event that ended until the sender's event has ended too, and drops it at a later start.

**One program per agent.** An agent with a state file or a journal keeps them in its own folder, and the program that starts it locks the folder (the file `lock` in it) for as long as the program runs. A second program that starts the same agent waits up to 5 seconds for the folder (a program that is just ending, as in a restart, lets go of it), then stops with a panic, `the agent RefundBot already runs in another program: its folder agents/RefundBot is locked`, as a second database server refuses a data folder in use. The lock is the operating system's, so a program that crashed holds none. The same program may start the agent again: that is another handle of the same agent (8.8).

| Mode | Capability calls | Limits and approvals |
|---|---|---|
| `observe` | Run normally | Evaluated and **reported only**, in the audit log: `would be refused (limit broken: amount <= 10_000)`, `would need approval by finance (amount > 5_000)` |
| `suggest` | Every call waits for a person to approve it | Shown alongside each request |
| `enforce` | Run automatically when allowed | **Enforced**: blocked calls fail, approvals pause |

An agent without a `mode` runs in `Enforce` mode: its limits and approvals always act.

The settings are worked out when the program is compiled, with paths relative to the folder of `kavach.toml`. So an executable made by `kavach build` keeps the mode, audit log and state file it was built with.

Separately, `kavach run --dry-run` runs any program **and changes nothing outside it**. Each call of a capability is checked against limits, logged, and answered with a simulated result; only files, and the program's variables and arguments, are read for real (below). Use it to test agents safely.

A simulated result is a value of the method's return type, generated like a test input (11.3) from a fixed seed, so every dry run of a program gives the same results. `ask<T>` is answered the same way, with a value of `T`, so no model is called and nothing costs. Each simulated call is printed to the error output:

```
[dry run] Payments.refund(order_id: 1042, amount: 1499) -> Receipt(id: "a")
[dry run] Payments.refund(order_id: 1043, amount: 90000) refused: limit broken: amount <= 10_000
```

A call a limit or an approval refuses fails as it would in a real run, and says so on the line.

**Built-in capabilities in a dry run** ([decision 0276](../../decisions/0276-a-dry-run-touches-nothing.md)). People use a dry run to see what their real program would do. So it must find the program's files and settings, and it must change nothing. Reads of files are real. Every write goes to memory, and everything else that acts outside the program, or is private, is simulated:

| Capability | In a dry run |
|---|---|
| `Fs.read` | Real: the program's own files. What the run changed, it reads back changed |
| `Fs.write` | In memory, over the real disk: writing, appending, renaming, copying, removing, folders, links, permissions, owners and every `FileWriter`. Nothing reaches the disk, no temporary file or lock either |
| `Net` | The fake network of 11.5, a `GET` too: a `connect` fails or reaches the fake server, decided by the address, and every `listen` and `bind` fails |
| `Env` | Real: the variables and `cli.args()`. A program can't change them |
| `Process` | No program is started: `process.start` gives a child that printed nothing and ended with exit code 0. `app.open` opens nothing and succeeds |
| `Clipboard`, `Keychain` | Empty ones in memory, for reads too: what a person keeps there is private |
| `Window`, `Input` | Windows in memory, with the generated events of 11.5, which end in `Closed`, so a window's loop ends. Nothing is drawn on a screen, dialogs cancel, and no notification or tray icon is shown |
| `Audio`, `Microphone`, `Serial` | As on a machine with no such device (11.8) |
| `System` | Real: facts of the machine, and its changes from `system.events` |
| `System.critical` | Reads are real. An action (`terminate`, `free_port`, `add_user`, `remove_user`, `lock`) isn't taken, and succeeds |
| `Ai` | Simulated answers, as above |
| `Approvals` | No one is asked: a call that needs approval is refused, `not approved by finance (amount > 50)`. No request is kept, so `agents.waiting()` is empty |
| `Foreign`, `extern` | C code has no simulated form: the run stops with a panic at the call, naming it |
| `Console`, `Clock`, `Random`, `Gpu` | Real: they change nothing outside the program |

Each built-in call that would have changed something, reached the network or started a program prints a line too, with its path, address or name, but not what it writes:

```
[dry run] fs.write_text("out/report.txt")
[dry run] fs.rename("out/report.txt", "out/report-old.txt")
[dry run] process.start("git", ["push"])
```

- **A write fails as the real one would** when its folder isn't there, when a folder is in the way, and when the file is read-only. Whether the system would refuse it for another reason (the program's rights, a full disk) isn't known, so it succeeds.
- `app.data_dir` and the others (14.30) give the real path, and make the folder in memory. `app.crash_reports` writes no report.
- `fs.watch` hears the changes other programs make on the real disk, not the run's own, which are only in memory.
- `std.log`'s events go to the console, not to the file or the collector `[log]` names (14.12). An agent's audit entries (8.6) are printed to the error output, not added to its log.
- `spawn process` (9.8) and `plugin.load` (8.10) work. The child is a dry run itself, with changes of its own, and a plugin can only call what the program gives it.
- A dry run is the interpreter's: `--native` can't be given with it, and a built program has none.
