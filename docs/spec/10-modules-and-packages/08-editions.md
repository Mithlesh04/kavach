# 10.8 Editions

From version 1.0 on, Kavach promises: **code that compiles today keeps compiling, and does the same.** The promise covers every stable part of Kavach ([12.8](../12-maintainability.md#128-stable-and-experimental-features)).

A change that would break the promise comes only in a new **edition**. Each package chooses its edition, so a new version of Kavach alone breaks nothing:

```toml
edition = "2026"
```

- A package that names no edition counts as edition `2026`, the first, so a later edition never changes it. `kavach new` writes the edition down.
- Packages on different editions work together in one program.
- `2026` is the first edition and the only one so far. An edition Kavach doesn't have (`"2062"`) is an error that names the ones it has.
- `kavach fix --edition 2029` upgrades code automatically.
- Editions come out rarely (every few years) and only with a migration tool.

**What a minor version may add.** Versions 1.1, 1.2 and so on add to Kavach without a new edition. A program can notice some additions:

| A minor version may add | What you may see | What to do |
|---|---|---|
| A public type, function or method in the standard library | An error, when your `extend` gives a standard type a method of the same name (`duplicate`, 2.5), or when two modules you use now both have a type you name (14.1) | Rename or remove your method; write the type with its module, `gpu.Screen` |
| A method on a built-in type, such as `String` | The same `duplicate` error for an `extend String` | Rename or remove your method |
| A variant of a public union or error type of the standard library | A `match` on it with no `_` arm misses a case (`not-covered`) | End such a `match` with `_` (below) |
| A parameter with a default | An error, when you give the function as a value: its type has one more parameter | Give a lambda: `xs.map(x => scale(x))`, not `xs.map(scale)` |
| A field with a default in a public record of the standard library, such as `ServeLimits` | Nothing, as records are made with named fields and a pattern may leave fields out (1.12); printed, it shows one more field | Compare fields, not the printed text |
| A compiler warning | `kavach build --release` stops on it (12.7) | Fix it, or set `warnings = "allow"` |
| Other words in a message, a panic or an error | A test that compares the text fails | Compare the message's code (13.6) or the error's variant |

```kavach
use std.fs

fn explain(e: FsError) -> String {
    match e {
        FsError.NotFound(path) => `there is no {path}`,
        _ => `{e}`,                 // also takes the variants a later version adds
    }
}
```

**What isn't a breaking change.** Three changes may come in any version, and the release notes list them:

- Fixing a wrong result: Kavach did something else than this spec says.
- Refusing a program that always fails, such as a call that always panics (7.7).
- Closing a hole in safety or security: refusing a program that the rules of memory, capabilities or secrets were meant to refuse.

**What was never promised:** speed, memory and the size of programs; the cases `kavach test` makes, so a new version may find a mistake an older one missed; the files in `.kavach/`; and the Rust crates Kavach is built from.
