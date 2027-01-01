# 10.2 use

```kavach
use orders                          // then write orders.total(...)
use billing.invoice                 // then write invoice.create(...)
use billing.invoice.{Invoice, create}   // bring names in directly
use std.json                        // standard library
use stripe                          // a dependency, by package name
use std.time.Date as Day            // rename
```

Names are brought in one by one: there is no `use orders.*`. A module is named by its place in `src/`, wherever the `use` is: there is no `use ./orders`.

Resolution order: local modules (from `src/`), then `std`, then dependencies. A local module with the same name as a dependency is a compile error. Rename one of them.

A name written through a module must be one the module has: `orders.Nonsense` and `fs.Nonsense` are `unknown-name` (13.6), wherever a type goes: an annotation, a type argument, a pattern, after `is`. The message offers the module's closest public name, if one is close. A module's own name is neither a type nor a value: `to: log` and `const j = json` are compile errors (`wrong-place`). For example:

```kavach
use std.fs

fn explain(e: fs.FsEror) -> String { … }   // error: module `std.fs` has no type `FsEror`; did you mean `FsError`?
```

A name that is missing its `use` is an error that gives the line to write, when a module of the program is named so or has a `pub` name like it. Nothing is brought in by itself. For example:

```kavach
fn main() {
    print(orders.total(2))   // error: `orders` is not defined: for the module, write `use orders` at the top of the file
    print(total(2))          // error: `total` is not defined: module `orders` has it, so write `use orders.{total}` at the top of the file
}
```

After `use std.m`, a standard library type may be written bare or through its module: `FsError` and `fs.FsError` are one type, in variants and patterns too (`fs.FsError.NotFound`). A name that two of the modules used share must be written through its module (14.1).

The **prelude** is always available without `use`. A program can't declare the functions, the capabilities and the basic types again, so each means the same everywhere; another built-in type's name, such as `Task`, is the file's own when it declares one ([1.15](../01-basics/15-reusing-names.md) has the lists):

- **Functions:** `print`, `debug`, `ask`, `panic`, `env`, `embed`, `embed_text`, `embed_dir` (10.16), `site_id` (inside a hook, 3.11), `reveal` (8.7), and `alloc` and `free` (inside `unsafe`, 6.4).
- **Types and interfaces:** the built-in ones, such as `Int`, `String`, `Range`, `Task`, `Shared`, `Channel`, `Error` and `Display`.
- **Capabilities:** the built-in ones, such as `Fs`, `Net`, `Env` and `Ai` (8.1).

**A new prelude name arrives only with a new edition** (10.8). A package on an older edition doesn't have the name, so its own function or type of that name keeps working; `kavach fix --edition` renames it when the package moves to the new edition. Other additions need no edition: a method, a standard library module, and a standard library type, which the program's own type of that name wins over (14.1).

**A `use` never replaces a name.** A name a `use` brings in that the file has already, as a function, a type, a constant, a module or from another `use`, is the error `duplicate` (1.15). Rename one with `as`:

```kavach
use orders.{total}                   // error: `total` is already declared in this file

fn total() -> Int { 3 }
```

**Re-exports.** `pub use` in a module makes the names it brings in part of that module too, for the package's other modules; `pub(out) use` offers them to other packages as well, so a package can declare each public type in a file of its own and show them all from its root ([decision 0101](../../decisions/0101-re-exports.md)):

```kavach
// src/lib.kav of the package `pg`
pub(out) use client.{Client, connect}
pub(out) use pool.{Pool}
```

```kavach
// a program using `pg`
use pg

const c = pg.connect(url)        // the `connect` declared in pg's client.kav
const p: pg.Pool = pg.Pool(…)
```

- A re-exported name is the same declaration, not a copy: `pg.Client` and `pg.client.Client` are one type.
- Only names are re-exported, and each must be `pub` where it is declared (`pub(out)` for `pub(out) use`). `pub use orders`, a whole module, is a compile error.
- A re-exported name can be re-exported again.

