# 0162. Provided values: `provide Name = value { … }` and `Name.current()`

- **Status:** Accepted (a maintainer's choice, 2026-12-02)
- **Date:** 2026-12-02
- **Changes:** spec [3.12](../spec/03-functions.md#312-provided-values), [1.6](../spec/01-basics/06-keywords.md#16-keywords) (`provide`); the parser, the checker (`provided.rs`), the interpreter, KIR and the native run-time library's scope stack

## Context

A UI framework passes the running component, the theme and the locale to code many calls down. A server passes a request's id to its log lines. Passed as arguments, such a value goes through every function between, even those that never read it. React has context for this, Go a `context.Context` argument, Kotlin `CompositionLocal`, Scala implicits.

The UI research asked for a typed value a block provides to the functions it calls (to-do step 7, item 2, ask 23). On 2026-12-02 a maintainer chose `provide Name = value { … }`, with `Name.current()` read by any function called inside the block: typed and checked, not leaking past the block, and kept by tasks spawned inside. Each part in its smallest form ("do not make Kavach over-engineered").

## Decision

**1. The name is a type.** `Name` is a record, union or distinct type the program declares, with no type parameters. No new kind of declaration is needed: the type already gives a name, a value type and who may use it (`pub`). Two values that hold the same kind of data get two distinct types (`type Locale = distinct String`, spec 2.21), which costs nothing at run time.

```kavach
type Locale = distinct String

fn greet() -> String {
    const locale = Locale.current() ?? Locale("en")
    if locale.value == "hi" { "namaste" } else { "hello" }
}

fn main() {
    provide Locale = Locale("hi") {
        print(greet())       // namaste
    }
}
```

**2. `Name.current()` gives `Name?`.** `none` when no block provides one. The type system makes the reader handle it, and `??` gives a default at the read. A type with its own `current` function can't be provided.

**3. The block is a plain block,** as for `log.span` (spec 4.8): `try`, `return`, `break` and `continue` work as without it, and the value ends however the block ends. An inner `provide` of the same type hides the outer one in its block.

**4. Lookup follows calls, not where code was written.** A lambda reads what is provided where it is called.

**5. Tasks keep what was provided where they were spawned,** as it was at the spawn, even after the block ends, as their own copies. A value a task provides stays in that task and the tasks it spawns.

**6. Where it lives.** The interpreter keeps a stack of values for each task, which a spawned task copies. Native code puts each value on the task's scope stack, where spans and seeds already are (`runtime/native/src/rt_scopes.rs`), so the code that leaves a block given to a call (4.8) however it ends also ends a provided value. A task spawned there keeps a reference, or a copy when it runs on another thread. Each value is looked up by its type's number, from the innermost entry out.

## Consequences

- A value reaches code many calls down with no argument, and tests (11.2) see `none` unless they provide one.
- A read is checked by its type: no casts, no missing-key panics.
- A missing value is found while running, not while compiling: a function can't say it needs one.
- One value per type at a time; a second value of the same kind needs a distinct type.
- Reading costs a scan of the task's scope stack, which holds a handful of entries.

## Alternatives considered

- **A declaration of its own,** `context Theme: ThemeData = default`. Rejected: a new keyword and a new kind of declaration, when the type already names the value.
- **A declared default.** Rejected: it needs that declaration; `?? default` at the read does the same, and a reader may want a different default.
- **A compile error when nothing provides the value** (a `needs Theme` clause). Rejected: every function between the block and the read would have to carry the clause, which is what passing an argument does.
- **A panic when nothing provides the value.** Rejected: not checked; `Name?` makes the reader decide.
- **Values keyed by text** (`provide "theme" = …`). Rejected: not typed.
- **A lambda keeping what was provided where it was made.** Rejected: a different rule from spans and seeds (4.8), and a closure would have to carry the stack.
- **Tasks not keeping the values.** Rejected by the maintainer's choice: a request's id must follow its work into tasks.
