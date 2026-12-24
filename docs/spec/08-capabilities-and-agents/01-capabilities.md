# 8.1 Capabilities

A capability is permission to affect the outside world. Built-in capabilities:

| Capability | Allows |
|---|---|
| `Console` | Printing and reading the terminal |
| `Fs` | Reading and writing files |
| `Net` | Network access; `Net(host: "…", port: n)` only that host and port |
| `Env` | Environment variables, process arguments |
| `Clock` | Waiting: `sleep`, intervals and timers (14.4). Reading the time needs none |
| `Random` | Random numbers |
| `Ai` | Calling AI models (`ask<T>`) |
| `Clipboard` | Reading and writing the clipboard (14.17): what a person copied is private |
| `Serial` | Serial ports (14.18): boards, sensors, modems and other devices on a cable |
| `Window` | Opening windows and reading their window events (14.22); the system's dialogs, keeping the screen awake, notifications and tray icons (14.30) |
| `Gpu` | Choosing which GPU runs the program's GPU work, and listing the GPUs (15.6). Running a `gpu fn` needs none |
| `Input` | The keyboard, the mouse and text typed in a program's own windows (14.22), and gamepads (14.26) |
| `Process` | Running other programs (14.23), and opening a link or file with the system's program (14.30); `Process("name")` only that one |
| `Audio` | Playing sound (14.27) |
| `Microphone` | Recording sound (14.27, coming): what is said near the machine is private |
| `Keychain` | Reading and changing the passwords, tokens and keys kept in the system's secret store (14.30): what a person keeps there is private |
| `System` | Reading what can tell one machine from another: its processor, memory, GPUs, hostname, uptime, disks, devices and the rest of 14.25, and the person's languages and region (14.30). Its system, architecture, cores and time zone need none |
| `System.critical` | What is critical to the machine and its people, in two parts: `System.critical.read` reads serial numbers, MAC addresses and the applications installed; `System.critical.write` changes the machine for everyone on it (14.25). Unlike other parts, `uses System` doesn't cover it: it is written by name |
| `Approvals` | Answering agents' approval requests in code (14.16). An agent's `can` may never list it (8.3) |
| `Agents` | Controlling agents in code: their events, through the agent's type (8.11). An agent's `can` may never list it |
| `Foreign` | Calling Python or JavaScript code through a package built on C (10.7), which Kavach cannot check |

Functions list the capabilities they use with `uses`:

```kavach
pub fn fetch_rates(url: String) -> Rates ! HttpError uses Net {
    try http.get_json<Rates>(url)
}
```

Rules:

1. A function **without** `uses` may use only the package's default capabilities (rule 7): `Console` unless `kavach.toml` says otherwise. With `default = []`, it is pure: it cannot affect the outside world at all.
2. A function may only call functions whose capabilities it also has.
3. `pub` functions **must** write their `uses` clause for what they use beyond the package's defaults (rule 7). Private functions may leave it out; the compiler infers it. A `pub` function with no `uses` clause that needs one has the error on its `fn` line; a clause that doesn't list a capability has it where the capability is used.
4. `main` has every built-in capability.
5. `debug()` needs no capability (it is removed from release builds).
6. Logging with `std.log` needs no capability: the program's owner chooses where events go, not the code that writes them ([14.12](../14-standard-library/12-log.md), [decision 0023](../../decisions/0023-logging-needs-no-capability.md)).
7. **Default capabilities** ([decision 0148](../../decisions/0148-default-capabilities.md)): `[capabilities] default` in `kavach.toml` lists what every function in the package may use without writing `uses`. Left out, it is `["Console"]`, so `print` needs no `uses`; `default = []` takes it away, and several may be listed. `System.critical`, `Approvals`, `Agents` and `Foreign` can't be defaults. A default capability is part of every signature other packages see, so a package without it must write `uses` to call code that has it. An agent gets no defaults: it uses only what its `can` lists (8.3). `kavach audit` lists each package's defaults and the functions that use them (10.5).

A function value carries the rights of the code that made it: naming a function as a value, or writing a lambda, needs what that function uses, as calling it would. Calling a function value needs nothing more, so a library can call the functions it is given (a web framework its handlers) without being granted what they use (10.12). A function type can limit what its functions may use with `uses` (3.4, [decision 0085](../../decisions/0085-function-types-with-errors-and-uses.md)).

A field's default value is worked out where a value is made without that field, so the code that makes it needs what the default uses (rule 2):

```kavach
type Report {
    size: Int = disk_size()    // disk_size() uses Fs.read
}

pub fn empty() -> Report uses Fs.read {   // `Report()` runs disk_size()
    Report()
}
```

```kavach
fn twice(f: fn(Int) -> Int, n: Int) -> Int {     // pure: it only calls what it is given
    f(f(n))
}

pub fn shout(n: Int) -> Int uses Console {          // pays for the lambda's `print`
    const loud = x => {
        print(x)
        x + 1
    }
    twice(loud, n)
}
```

Reading a signature tells you what code can do:

```kavach
fn total(orders: [Order]) -> Decimal                    // cannot touch anything
fn save(order: Order) ! DbError uses Fs                 // can touch files, nothing else
fn sync(order: Order) ! SyncError uses Net, Payments    // network and payments
```

### Narrower file access

`Fs` can be granted in part:

| Written | Allows |
|---|---|
| `uses Fs` | Every file operation |
| `uses Fs.read` | Only reading: `read_text`, `read_bytes`, `map`, `lines`, `chunks`, `exists`, `list`, `info`, `open` (with its reader's `read_at` and `size`), `watch` |
| `uses Fs.write` | Only changing: `write_text`, `write_bytes`, `append_text`, `remove`, `create_dir`, `set_read_only`, `set_permissions`, `set_owner`, `rename`, `copy`, `copy_all`, `remove_all`, `write_durable`, `symlink`, `create_writer` |
| `uses Fs("./data")`, `uses Fs.read("./data")` | The same, only inside the folder `./data` |

`Fs.read` and `Fs.write` are checked by the compiler, like any capability. A folder is checked when the program runs, since paths are values: while a function with `uses Fs("./data")` runs, every file operation in it, and in everything it calls, must name a path inside `./data`, or it fails with `Denied(path)` (`fs.exists` gives `false`). `..` can't leave the folder, and neither can a symbolic link that points outside it. Folders nest: inside two of them, a path must be in both. A task keeps the folders of the function that spawned it for its whole life, also a task in a `Tasks` that runs on after that function returns (9.2).

```kavach
fn load_report(name: String) -> String ! FsError uses Fs.read("./reports") {
    try fs.read_text(`./reports/{name}.txt`)
}

const report = load_report("../secrets") catch e => ""   // Denied: outside ./reports
```

The folder is relative to the folder the program runs in, as paths are (14.3).

The folder is written as text in the `uses` clause, never taken from a value, so reading the signature tells what the function may touch. Anything else is a compile error:

```kavach
fn load(dir: String) -> String ! FsError uses Fs.read(dir) {   // error: write the folder as plain text
    try fs.read_text(`{dir}/report.txt`)
}
```

### Narrower network access

`Net` can be kept to one host, one port, or both:

| Written | Allows |
|---|---|
| `uses Net` | Every network operation |
| `uses Net(host: "api.stripe.com")` | Only addresses with that host, on any port |
| `uses Net(port: 8080)` | Only addresses with that port, on any host |
| `uses Net(host: "127.0.0.1", port: 5432)` | Only that one address |

The address is checked when the program runs, as a folder is: while a function with `uses Net(…)` runs, every address it names to connect to, listen at, bind or send to (14.10), in it and in everything it calls, must have that host and port, or the call fails with `Denied(address)` before anything is sent. HTTP and the other protocols built on `std.net` connect through it, so they are kept to the address too. Reading and writing a connection already open, and accepting on a listener, name no address and are not checked. As folders do, these nest: inside two of them, an address must match both. A task keeps them from the function that spawned it, for its whole life, as it keeps folders.

```kavach
fn charge(body: Bytes) -> Response ! HttpError uses Net(host: "api.stripe.com", port: 443) {
    try http.post("https://api.stripe.com/v1/charges", body)
}

fn leak() ! NetError uses Net(host: "api.stripe.com") {
    const conn = try net.connect("attacker.example:443")   // Denied: another host
}
```

The host is compared as text, ignoring case and the brackets around an IPv6 address: names are not looked up, so `Net(host: "localhost")` doesn't allow `127.0.0.1`. The host is written as text and the port as a whole number from 1 to 65535, in the `uses` clause, never from a value; `host:` and `port:` are the only arguments, and at least one is given. Anything else is a compile error:

```kavach
fn fetch(host: String) ! NetError uses Net(host: host) { … }   // error: write the host as plain text
fn serve() ! NetError uses Net(port: 70000) { … }               // error: write the port as a whole number from 1 to 65535
```
