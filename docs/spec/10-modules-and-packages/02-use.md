# 10.2 use

```kavach
use orders                          // then write orders.total(...)
use billing.invoice                 // then write invoice.create(...)
use billing.invoice.{Invoice, create}   // bring names in directly
use std.json                        // standard library
use stripe                          // a dependency, by package name
use std.collections.Set as HashSet  // rename
```

Resolution order: local modules (from `src/`), then `std`, then dependencies. A local module with the same name as a dependency is a compile error. Rename one of them.

A name written through a module must be one the module has: `orders.Nonsense` and `fs.Nonsense` are `unknown-name` (13.6), wherever a type goes: an annotation, a type argument, a pattern, after `is`. The message offers the module's closest public name, if one is close:

```kavach
use std.fs

fn explain(e: fs.FsEror) -> String { … }   // error: module `std.fs` has no type `FsEror`; did you mean `FsError`?
```

After `use std.m`, a standard library type may be written bare or through its module: `FsError` and `fs.FsError` are one type, in variants and patterns too (`fs.FsError.NotFound`). A name that two of the modules used share must be written through its module (14.1).

The **prelude** is always available without `use`: built-in types, `print`, `debug`, `ask`, `panic`, `env`, `embed`, `embed_text`, `embed_dir` (10.16), `site_id` (inside a hook, 3.11), `Shared`, `Channel`.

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

