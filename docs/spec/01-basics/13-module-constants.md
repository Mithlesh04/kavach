# 1.13 Module constants

A `const` at the top level of a file, outside any function, is a **module constant**: every function in the file can read it. `pub const` lets other modules read it too, as `module.name` or through `use` (10.1).

```kavach
const count = 1_000_000
const speed: Float32 = 2.5
pub const version = "1.4"

fn step(x: Float32) -> Float32 {
    x + speed
}

fn main() {
    print(`{count} particles at {step(0.0)}`)
}
```

- A module constant the program reads is worked out once, before `main` starts, in the order the constants are written, the constants of a module a file uses before its own. So a constant's value names only constants written above it: one written below, or the constant itself, "isn't defined yet" (`unknown-name`, 13.6). A lambda in it may name any, as it reads them when it is called. Its value never changes, as any `const`'s. One that nothing reads is left out: no code and no work at start, so a panic in it never happens (and it is warned as unused, 1.4).
- Its value may use numbers, text, other module constants, and calls of functions, but no capability, and nothing that can fail without `catch` (5.3): it is worked out before `main` has run anything.
- It can't hold a `Shared` (6.2), a task (9.2), a channel (9.4), a stream (2.22, read once, so also a record that holds one, such as a `Response`) or a value of a type that implements `Drop` (6.1), anywhere inside it: not as a record's field, a list's item or an optional's value either. A function is fine, unless it keeps one of these: `const next = counter()`, where `counter` returns a lambda that changes a `Shared` of its own, is the same error, and so is a value behind an interface that holds one. The compiler follows the functions that make the value, and refuses the constant when a lambda there keeps such a variable. A constant is one value that never changes, so it must not hide state that the whole program shares, or something that runs or must be cleaned up. The error says to create the value in `main` (in a script, with `let`) and pass it to the functions that use it:

```kavach
const area = width * 2              // error: `width` isn't defined yet: move it above `area`
const width = 3
```

```kavach
const visits = Shared(0)            // error: `visits` is a module constant, … so it can't hold a `Shared`

fn visit(hits: Shared<Int>) {
    hits.update(n => n + 1)
}

fn main() {
    const hits = Shared(0)          // fine: a value of `main`, passed on
    visit(hits)
    visit(hits)
    print(hits.get())               // 2
}
```

**A `const` that uses a capability** means one of two things, by whether the file has `fn main`:

| The file | `const notes = fs.read_text("notes.txt") catch ""` at the top level |
|---|---|
| Has `fn main` | An error: a module constant is worked out before `main`, which hasn't run anything yet. Work it out in `main` |
| Is a script, with no `fn main` (1.3) | One of the script's statements, run in its place, as the script's other lines are. It isn't a module constant: a function can't read it, and the error says to pass it as an argument |

```kavach
// A script: no `fn main`.
use std.fs

const notes = fs.read_text("notes.txt") catch "missing"   // a statement of the script
const limit = 3                                            // a module constant

fn show() -> String {
    `{limit}`            // fine; reading `notes` here is an error
}

print(show())
print(notes)
```

The difference keeps a script's first line, `const text = try fs.read_text(path)`, as natural as it reads, while a program with `fn main` has one kind of top-level `const` only.

- A `let` at the top level is a statement of `main` (1.3), and so is every other statement there. A function can't read it, as it is a variable of `main`: the error says so, and to make it a `const` or pass it as an argument. So is a `const` that names several values at once (`const (a, b) = pair()`).
- The interpreter keeps the value for the whole program. Native code keeps one whose value is data made at run time (a list, a dict, a record, text built by a call) once per thread: the first read on a thread works it out, later reads on that thread share it, and it is let go of when the thread ends. Reference counts aren't shared between threads, so each thread has its own copy. Other constants (a number, text written out) are worked out again at each read, which the compiler folds into the code that reads them. Every copy is the same value, since nothing it uses can change. A tagged literal whose checker gives the value (10.15) is made again from constants, with no checking or reading of its text. Either way, every constant the program reads is worked out once before `main`, so a panic in one comes first.
- Its name is `snake_case`, as any value's (1.5): `const COUNT = 10` is an error that says so. That error is the only one: the constant's reads get none.
- A panic while working one out stops the program before `main` starts, with the constant's line.
