# 1.3 Entry point

A program starts at `fn main()`.

```kavach
fn main() {
    print("Hello, world!")
}
```

`main` takes no parameters: `fn main(args: [String])` is a compile error. A program reads its arguments with `cli.args()` (14.6).

For scripts, the entry file may contain top-level statements instead. They become the body of `main`. A top-level `const` is a module constant instead (1.13), in any file, even one with `fn main`; in a script, one that uses a capability stays a statement, as 1.13 shows.

```kavach
print("Hello, world!")
```

A top-level `try` in a script that fails ends the program as `main ! Error` would: `error: <message>`, exit code 1 (5.8).

```kavach
const text = try fs.read_text("notes.txt")    // a missing file: error: …, exit code 1
print(text)
```

Only the entry file may contain top-level statements, and only when it has no `fn main`: there they would never run, so a statement outside `main` in a file with `fn main` is a compile error. Move it into `main`, or make it a `const`.

A script's statements are the body of a `main ! Error` (5.5): a top-level `try` that fails ends the program, which prints the error and exits with code 1.

```kavach
use std.fs

let notes = try fs.read_text("notes.txt")    // no such file: the error is printed, exit code 1
print(notes.len())
```
