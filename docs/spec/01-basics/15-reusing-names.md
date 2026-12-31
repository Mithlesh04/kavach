# 1.15 Which names you may reuse

A reader can always tell what a name means ([decision 0288](../../decisions/0288-names-you-may-reuse.md)):

- **A name other code relies on never changes its meaning.** `panic("…")`, `String` and `uses Fs` mean the same in every file of every program.
- **Any other built-in type's name is the file's own, if the file declares one.** A to-do app may have a `type Task`.
- **A name has one meaning in a scope.** Two things of one name in a file, or in a block, are an error. The one exception is a tag's name (1.16), which names a function: variables and modules of that name are skipped there, so in `for p in prices { <p>{p}</p> }` the tag is the function `p` and `{p}` the price.
- **An inner scope may reuse an outer name,** and an error that follows from it says so.

```kavach
fn panic(message: String) {      // error: `panic` is built into Kavach, so your program can't define its own
    print("ignored")
}
```

Without the first rule, `panic("negative age")` would print and the program would run on, and nothing at the call would show it.

| Kind of name | May you reuse it? | Example | What you see |
|---|---|---|---|
| A keyword (1.6) | No, nowhere | `const type = 1`, a field `type` | `` `type` is a keyword, so it can't name a variable: choose another name `` |
| A contextual keyword (1.6) | Yes, everywhere but in its one place | `let on = 2`, `fn select()`, `r.test` | Nothing |
| A built-in function (10.2): `print`, `panic`, `env`… | Not for a function or a tag | `fn panic(s: String)` | `` `panic` is built into Kavach, so your program can't define its own: choose another name, such as `stop_with` `` |
| | Yes for a variable, constant or parameter that isn't a function | `let env = "prod"`, `debug: Bool` | Nothing; `env("HOME")` is then an error that says which `env` it is |
| | Not for one that holds a function | `fn each(print: fn(Int))` | `` `print` is built into Kavach, so a name that holds a function can't be `print` `` |
| | Yes for a method, a field or a variant | `logger.print(x)`, `doc.debug` | Nothing: each is reached through something |
| | Yes for what a module offers, with `pub use … as` (below) | `log.print(x)` | Nothing |
| | Not through a `use` that brings the function in alone | `use log.{print}` | `` `print` is built into Kavach, so a `use` can't give that name another meaning `` |
| A basic type (list below): `String`, `Int`, `Bytes`… | No: not for a type, interface, agent or type parameter, in any file | `type Bytes { … }`, `fn f<String>(…)` | `` `Bytes` is built into Kavach, so your program can't define its own `` |
| A built-in capability (8.1): `Fs`, `Net`, `Window`, `Input`… | Never, in a program or in a package | `capability Fs { … }`, `type Net { … }` | `` `Fs` is built into Kavach, so your program can't define its own `` |
| Any other built-in type or interface (list below): `Task`, `Range`, `ParseError`… | Yes: the file's own is meant | `type Task { … }` | Nothing; an error where the two meet says which is which |
| | Not for a type of another package that a `use` brings in alone | `use geo.{Range}` | `` `Range` is built into Kavach, so a `use` can't give that name another meaning ``; write `geo.Range` |
| Any built-in type, for a variant | Yes | `type Kind = List \| Item`, written `Kind.List` | Nothing |
| A standard library type seen without `use` (14.1): `Json`, `Duration`… | Yes: the file's own type is meant | `type Duration { … }` | Nothing |
| A module the file uses | Yes, in an inner scope | `let math = 5` after `use std.math` | Nothing; `math.sqrt(4.0)` is then an error: `` `math` here is the variable from line 3, not the module `std.math` `` |
| The program's function, type or constant | Yes, in an inner scope | `let total = 5` in a function, beside `fn total()` | Nothing; `total()` is then an error that says which `total` it is |
| An outer variable or a parameter | Yes, in an inner scope: a block, a loop, a `match` arm, a lambda | `for a in xs` in `fn f(a: Int)` | Nothing; a warning when the new one is never used (1.4) |
| A type parameter named like the program's type | Yes | `type T { … }` and `fn f<T>(x: T)` | Nothing; an error about `T` says which it is |
| A function of your own named like another language's word: `switch`, `class`, `throw` | Yes | `fn switch(lamp: Int)`, `switch(2)` | Nothing; `switch (day) { … }` is an error that says to write `match` (13.6) |
| Two of one name in one file: functions, types, constants, modules, names a `use` brings in | No | `fn total()` and `use orders.{total}`; `use a.item` and `use b.item` | `` `total` is already declared in this file: rename one of them, or write `use orders.total as orders_total` `` |
| Two of one name in one scope: parameters, type parameters, variables, names in one pattern | No | `fn f(a: Int, a: Int)`, `let (a, a) = p` | `` `a` is already declared in this scope `` |
| A local module and a dependency of one name | No (10.2) | `src/geo.kav` and a dependency `geo` | `` the module `geo` in src/ has the name of the dependency `geo` `` |
| A type's name for a variable | No | `let Order = 5` | `` `Order` is a type, so a variable can't have its name `` |
| `self` | No: it is a keyword | `let self = 1` | `` `self` is a keyword, so it can't name a variable `` |
| `_` | Any number of times: it names nothing (1.4) | `let (_, _) = p` | Nothing; reading `_` is an error |
| `result` | Yes, but not for a parameter of a function with an `ensure` | `fn f(result: Int) -> Int ensure result > 0` | `` `result` in an `ensure` is the value the function returns (spec 7.2), so a parameter of this function can't be named `result` `` |

**Three groups of built-in type names.** Before you give a type of your own a built-in name, look it up here:

| Group | May your file declare it? | Example |
|---|---|---|
| Basic types | No | `type String { … }` is an error |
| Capabilities | No | `type Net { … }` is an error |
| Every other built-in type and interface | Yes, and in that file the name means yours | `type Task { title: String }` |

Every program uses the first two groups in its signatures, so `String` and `uses Net` must mean the same in every file. The names of the third group, such as `Task`, `Range` and `Index`, are ordinary words that programs need for their own things.

**The basic types,** which no file may declare again: `Int`, `Int8`, `Int16`, `Int32`, `UInt8`, `UInt16`, `UInt32`, `UInt64`, `UInt`, `Float`, `Float32`, `Decimal`, `BigInt`, `Bool`, `Char`, `String`, `Bytes`, `Unknown`, `Self`.

**The capabilities,** which no file may declare again: `Console`, `Fs`, `Net`, `Env`, `Clock`, `Random`, `Ai`, `Foreign`, `Clipboard`, `Serial`, `Approvals`, `Agents`, `Window`, `Input`, `Process`, `System`, `Audio`, `Microphone`, `Keychain`, `Gpu`.

**The types a file may have its own of:** `List`, `Dict`, `Set`, `Shared`, `Weak`, `Frozen`, `Ring`, `Range`, `Stream`, `StrView`, `TextBuilder`, `Task`, `Tasks`, `Channel`, `Sender`, `Receiver`, `Listener`, `Connection`, `UdpSocket`, `Ptr`, `Error`, `ParseError`, `InvariantError`, `SizeError`, `MemoryError`, `CliError`, `LibraryError`, `Regex`, `Display`, `Drop`, `Columns`, `Pipeline`, `Add`, `Sub`, `Mul`, `Div`, `Rem`, `MatMul`, `Neg`, `Pow`, `Comparable`, `Compare`, `BitAnd`, `BitOr`, `BitNot`, `BitXor`, `Shl`, `Shr`, `Index`, `IndexSet`, `Slice`, `Number`, `Floating`.

A file that declares one of these means its own by that name, and what gives the built-in one still does: `spawn` gives a task, `0..n` a range, `Int(text)` fails with Kavach's `ParseError`. Other files aren't touched: there `Task` is Kavach's, and yours is `todo.Task`, or `Task` after `use todo.{Task}`. An error where the two meet calls Kavach's "built-in":

```kavach
type Task {
    title: String
}

fn show(task: Task) -> String { task.title }

fn main() {
    const running = spawn show(Task(title: "buy milk"))
    print(show(running))      // error: expected `Task`, found `built-in Task<String>`
}                             // help: `Task` here is your type from line 1, not the built-in `Task` that `spawn` gives
```

In that file there is no way to write the built-in type's name (`Task<Int>`). Where you need both, put your own type in a module of its own.

A `Shared` and a channel are made by their type's name, so a file with its own `Channel` can use a built-in channel's ends, but not make one ([decision 0308](../../decisions/0308-own-shared-and-channel-types.md)). Make it in a file that doesn't declare its own:

```kavach
// src/tv.kav
pub type Channel {
    pub name: String
}

pub fn show_all(names: Receiver<String>) {       // the built-in channel's end
    for name in names {
        print(Channel(name: name).name)           // this file's own `Channel`
    }
}
```

```kavach
// src/main.kav
use tv

fn main() {
    const (put, take) = Channel<String>(capacity: 2)   // Kavach's, as this file has no `Channel` of its own
    put.put("News")
    put.close()
    tv.show_all(take)                                  // News
    const own = tv.Channel(name: "Sport")
    print(own.name)                                    // Sport
}
```

**A module may offer its own `print`,** under another name in its file. No file declares a function named `print`, a module's `pub fn` included: inside that file, `print(…)` could be read as either.

```kavach
// src/log.kav
pub use log.print_line as print    // other files write `log.print(…)`

pub fn print_line(message: String) {
    print(`[log] {message}`)       // Kavach's `print`, as in every file
}
```

```kavach
// src/main.kav
use log

fn main() {
    log.print("started")           // [log] started
    print("done")                  // done
}
```

- A C function keeps its C name, so `free` may be declared: in a module of its own, with `pub`, and called as `libc.free(p)` (10.7). In the module's own file too: a bare `free(p)` there is an error that names both. Kavach's `free` is called from another file.

**An error about a hidden name says which one is meant,** in a `help:` line under it:

```kavach
use std.math

fn main() {
    let math = 5
    print(math.sqrt(4.0))          // error: `Int` has no method `sqrt`
}                                  // help: `math` here is the variable from line 4, not the module `std.math`
```

**A built-in name is not a value.** A type is called or written after a `:`, a capability after `uses` or `can`, and a built-in function is called. Written where a value goes, each is a `wrong-place` compile error that says what to write:

```kavach
const texts = [1, 2].map(String)       // error: `String` is a type: write `x => String(x)`
const text = Fs.read_text("a.txt")     // error: `Fs` is a capability: write `fs.read_text(path)`
```

**New versions keep your names.** A new built-in name arrives only with a new edition (10.2, 10.8), so a name your program has today stays yours. A new contextual keyword needs no edition: it is an ordinary name outside its place.
