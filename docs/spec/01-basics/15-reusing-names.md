# 1.15 Which names you may reuse

A reader can always tell what a name means ([decision 0288](../../decisions/0288-names-you-may-reuse.md)):

- **A built-in name never changes its meaning.** `panic("…")`, `String` and `uses Fs` mean the same in every file of every program.
- **A name has one meaning in a scope.** Two things of one name in a file, or in a block, are an error.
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
| | Yes for a method, a field, a variant, or a module's `pub fn` | `logger.print(x)`, `doc.debug`, `log.print(x)` | Nothing: each is reached through something |
| | Not through a `use` that brings the function in alone | `use log.{print}` | `` `print` is built into Kavach, so a `use` can't give that name another meaning `` |
| A built-in type or interface (10.2): `String`, `Task`, `Range`… | No: not for a type, interface, agent, capability or type parameter, in any file | `type Range { … }`, `fn f<String>(…)` | `` `Range` is built into Kavach, so your program can't define its own `` |
| | Yes for a variant | `type Kind = List \| Item`, written `Kind.List` | Nothing |
| A built-in capability (8.1): `Fs`, `Net`, `Env`, `Ai`… | Never, in a program or in a package | `capability Fs { … }`, `type Net { … }` | `` `Fs` is built into Kavach, so your program can't define its own `` |
| A standard library type seen without `use` (14.1): `Json`, `Duration`… | Yes: the file's own type is meant | `type Duration { … }` | Nothing |
| A module the file uses | Yes, in an inner scope | `let math = 5` after `use std.math` | Nothing; `math.sqrt(4.0)` is then an error: `` `math` here is the variable from line 3, not the module `std.math` `` |
| The program's function, type or constant | Yes, in an inner scope | `let total = 5` in a function, beside `fn total()` | Nothing; `total()` is then an error that says which `total` it is |
| An outer variable or a parameter | Yes, in an inner scope: a block, a loop, a `match` arm, a lambda | `for a in xs` in `fn f(a: Int)` | Nothing; a warning when the new one is never used (1.4) |
| A type parameter named like the program's type | Yes | `type T { … }` and `fn f<T>(x: T)` | Nothing; an error about `T` says which it is |
| Two of one name in one file: functions, types, constants, modules, names a `use` brings in | No | `fn total()` and `use orders.{total}`; `use a.item` and `use b.item` | `` `total` is already declared in this file: rename one of them, or write `use orders.total as orders_total` `` |
| Two of one name in one scope: parameters, type parameters, variables, names in one pattern | No | `fn f(a: Int, a: Int)`, `let (a, a) = p` | `` `a` is already declared in this scope `` |
| A local module and a dependency of one name | No (10.2) | `src/geo.kav` and a dependency `geo` | `` the module `geo` in src/ has the name of the dependency `geo` `` |
| A type's name for a variable | No | `let Order = 5` | `` `Order` is a type, so a variable can't have its name `` |
| `self` | No: it is a keyword | `let self = 1` | `` `self` is a keyword, so it can't name a variable `` |
| `_` | Any number of times: it names nothing (1.4) | `let (_, _) = p` | Nothing; reading `_` is an error |
| `result` | Yes, but not for a parameter of a function with an `ensure` | `fn f(result: Int) -> Int ensure result > 0` | `` `result` in an `ensure` is the value the function returns (spec 7.2), so a parameter of this function can't be named `result` `` |

**The bare name stays Kavach's, in the module's own file too.** A module may offer a `print` of its own, and inside it `print(…)` is still the built-in one, so a module can wrap it:

```kavach
// src/log.kav
pub fn print(message: String) {
    print(`[log] {message}`)       // Kavach's `print`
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

- The entry file (`src/main.kav`, or a script) can't do this: no other file uses it, so nothing could reach its `pub fn print`.
- `pub use log.{print}` offers the name on: other files write `facade.print`, and the bare name stays Kavach's.
- A C function named like a built-in one (`free`) goes in a module of its own, marked `pub`, and is called through the module: `libc.free(p)` (10.7).

**An error about a hidden name says which one is meant,** in a `help:` line under it:

```kavach
use std.math

fn main() {
    let math = 5
    print(math.sqrt(4.0))          // error: `Int` has no method `sqrt`
}                                  // help: `math` here is the variable from line 4, not the module `std.math`
```

**New versions keep your names.** A new built-in name arrives only with a new edition (10.2, 10.8), so a name your program has today stays yours. A new contextual keyword needs no edition: it is an ordinary name outside its place.
