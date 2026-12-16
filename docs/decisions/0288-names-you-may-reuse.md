# 0288. Which names you may reuse

- **Status:** Accepted (a maintainer, 2026-12-16)
- **Date:** 2026-12-16
- **Changes:** spec [1.15](../spec/01-basics/15-reusing-names.md) (new), [1.6](../spec/01-basics/06-keywords.md), [10.2](../spec/10-modules-and-packages/02-use.md), [10.16](../spec/10-modules-and-packages/16-embedded-files.md)

## Context

A maintainer asked (2026-12-16) what happens when a program defines a function Kavach already has. This program ran:

```kavach
fn panic(message: String) {
    print("ignored")
}

fn withdraw(balance: Int, amount: Int) -> Int {
    if amount > balance {
        panic("not enough money")       // prints "ignored", and the program runs on
    }
    balance - amount
}
```

A reader of `withdraw` sees a call that stops the program. Nothing there, and no message, said that it doesn't. The same held for `print`, `env` and `debug`, for a type named `String`, and for a capability named `Fs`, which reads as permission to use files. The spec even said that a program's `embed` hides the built-in one.

Trying the other cases found three more that changed a meaning without a word:

- `use orders.{total}` in a file with its own `fn total`: the `use` won.
- `use a.item` and `use b.item`: the second won.
- `use math` (the program's) and `use std.math`: the program compiled, and panicked when it ran.

## Decision

1. **A program can't declare again what other code relies on:** a built-in function (as a function or a tag), a basic type (`String`, the numbers, `Bool`, `Char`, `Bytes`, `Unknown`, `Self`), or a capability (`Fs`, `Net`, `Window`…). The error is `duplicate`, and suggests another name. This covers dependencies too, so no package can offer a fake `Fs`. (`Shared` and `Channel` were on this list until [0308](0308-own-shared-and-channel-types.md).) Any other built-in type's name (`Task`, `Range`, `Number`, `ParseError`) is the file's own when the file declares one, as `Json` and `Duration` already were. Spec 1.15 has both lists. A dependency's type never takes such a name in your file.
2. **Something reached through something may have a built-in function's name:** a method, a field, a variant, and what a module offers with `pub use log.print_line as print` (`log.print`). No file declares `fn print` itself, not even a module's `pub fn`: a bare `print(…)` in that file could be read as either, and nothing there could name Kavach's.
3. **A variable, constant or parameter may have a built-in function's name when it can't be called** (`let env = "prod"`). Calling it is already an error, so the name can't mislead. When it holds a function it is refused.
4. **A `use` never replaces a name the file has.** It is the error `duplicate`.
5. **An inner scope may hide an outer name,** as before. Each error about the hiding name adds which one is meant, and where it is declared.
6. **A new prelude name arrives only with a new edition** (10.8), so rule 1 never breaks a program that compiles today.
7. **Every contextual keyword is in spec 1.6's table,** with the spots that could be read two ways. A test reads the table and uses each word as a name.

## Why

- **The call site is what people read.** A rule that needs the reader to search the file, or other files, for a `fn panic` doesn't help in a review.
- **Safety names carry promises.** `panic` stops, `reveal` marks where a secret leaves, `uses Net` says what a function may reach. Code review and `kavach audit` depend on them.
- **AI tools and people both write these names by habit.** An error with another name in it is fixed in one step.

## How other languages do it

| Language | A function named like a built-in one | A type named like a built-in one |
|---|---|---|
| Python | Allowed without a word: `def print(…)`, `list = [1]` hides `list`. A common beginner's mistake; only linters warn | The same |
| JavaScript | Allowed in a module or a function: `const alert = …`. Only a few names (`undefined`, `NaN`) can't change | `class String {}` in a module is allowed |
| Rust | `fn drop` and `fn print` are allowed, and hide the prelude's; macros (`panic!`) have names of their own, but can be redefined too | `struct String;` is allowed and hides the prelude's |
| Go | Allowed: `func panic(…)`, `len := 3`. Only linters warn | `type string int` is allowed |
| Java | No built-in functions, so it can't happen | `class String {}` is allowed, and hides `java.lang.String` in its package |
| Swift | `func print(…)` is allowed and hides Swift's; `Swift.print` reaches it | `struct String {}` is allowed, and `Swift.String` reaches the other |

All of them allow it, mostly so that a new built-in name never breaks old code. Kavach has editions for that (rule 6), so it can refuse.

## Consequences

- A few common words can't name a program's own type: `Window`, `Input`, `Process`, `System`. They are capabilities.
- A file with its own `Task` can't write the built-in one's name. It can still use one (`const t = spawn work()`). An error where the two meet says "`built-in Task<Int>`", and where yours is declared.
- The error texts for hidden names are longer by one line.
- A module that offers `log.debug` writes one more line, the `pub use`. The standard library's own `log.debug` is the exception.

## Alternatives considered

- **Allow it, as the other languages do.** Rejected: the `panic` example above. The reader can't tell.
- **A warning only.** Rejected: the program still runs with the wrong meaning, and a warning in a dependency is never seen.
- **Refuse every built-in type's name.** The first form of this decision. Rejected: `type Task` is the first type of every to-do app, and a wrong type is nearly always caught by the type checker, so less can go wrong than with a function.
- **Allow every type's name.** Rejected: `String` and `Int` are in nearly every signature, and `fn f(name: String)` would need a search of the file to read.
- **Allow a module's `pub fn print`, with a bare `print` meaning Kavach's there.** Rejected: a call meant for the file's own `debug` would silently be Kavach's.
- **Refuse every reuse, of variables too** (`let env = …`). Rejected: `env`, `debug` and `ask` are good names for plain values, and a value that can't be called can't be taken for the function.
- **Refuse all hiding of outer names.** Rejected: short inner scopes reuse names such as `n` and `item` safely, and adding a function at the top of a file would break code far below.
- **A prefix for the built-in ones** (`kavach.print`), as Swift has. Rejected: needed only if a program could hide them.
- **Allow a module's `pub fn print`, and refuse a bare `print` in its file.** Rejected: such a module couldn't print, as nothing there can name Kavach's. With the `pub use` form it can.

## Not decided: a field named like a keyword

Data from the web often has a key `type`, and some `in`, `from` or `match`. `from` and `test` are ordinary names. `type`, `in` and `match` are keywords, so no field can have them, and `json.decode` can't read such a key into a record. Today the key is read from a `Json` value, `j["type"]`.

**Proposal:** a keyword may name a field where only a field's name can stand: in a record type's body (`type: String`), in a call that makes a record (`Event(type: "paid")`), in `with`, and after a `.` (`event.type`), as JavaScript and TypeScript allow. It stays refused as a variable, so a pattern writes `{ type: kind }`. No mapping from one name to another is needed, so the record shows the keys the data has. The other way, a note on the field that gives its JSON name, adds a feature and lets the two names differ.
