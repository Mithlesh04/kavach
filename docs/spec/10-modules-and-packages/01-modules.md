# 10.1 Modules

- **One file is one module.** `orders.kav` is the module `orders`.
- **A folder groups modules.** `src/billing/invoice.kav` is the module `billing.invoice`.
- **A file whose name can't be a module's** gets a warning at its first line, as no file can `use` it: one with a character a name can't have (`my-orders.kav`), one that starts with a digit (`2nd.kav`), and a keyword (`agent.kav`) (1.5, 1.6). The warning says the name to give it; for a folder, it is given once. The file a program starts at and a library's root need no such name, as nothing uses them by it, and neither does a file in `tests/` (11.8).

  ```
  warning: no file can `use` `my-orders.kav`: its name has a `-`, so it can't name a module. Rename it, as `my_orders.kav` (spec 10.1)
   --> src/my-orders.kav:1:1
  ```
- A file in no project (10.3) can `use` only the standard library, not the files beside it. The error for a module that isn't there says so, and names `kavach new`; for a standard module written without its `std.`, as `use json`, it names `use std.json`.
- Everything is **private to its module** unless marked. `pub` lets the package's other modules use a name; `pub(out)` lets other packages use it too: the names a library offers ([decision 0127](../../decisions/0127-pub-out-for-what-a-package-offers.md)).
- **`pub(out)`** goes before `fn`, `type`, `const`, `interface`, `capability`, `agent`, `literal` and `use`. Only a library (`src/lib.kav`, 10.3) and its modules may write it: in an application it is a compile error, as no other package uses an application. A package may use only the `pub(out)` names of another; naming a plain `pub` one is a compile error that says so. A module of another package that offers no `pub(out)` name is private to that package: naming it, as `netcode.wire.head()`, is a `private` compile error (13.6) that names the module. The standard library offers all its `pub` names.
- **Unused names** (1.4 has the rule for variables): a function, method, type or module constant that nothing uses gets a warning. A private one is unused when nothing in its module uses it; a `pub` one when nothing in its package does ("`tokenize` is `pub`, but nothing in this package uses it: remove it, or make it `pub(out)`", the second half only in a library); a `pub(out)` one never is. `main` and names starting with `_` get none, nor do the functions and methods of an application's entry file that has no `main`: they are there to be tested (11). Nor do the names of a file a Kavach tool made, such as the register blocks of `kavach svd` (12.1).
- **An unused method** is one that no call in the package reaches. The compiler knows each value's type, so with a `total` on both `Order` and `Invoice`, `order.total()` uses `Order`'s alone, and `Invoice.total` gets a warning. A call in a `test` block, a contract or an `example` counts, and so does `x[#k]`, which calls a `len` (2.16). While the program has errors, a method whose name is written after some `.` gets no warning, as the wrong code may be its call. A method that an interface or a capability asks for (2.8) never warns, even when nothing calls it, nor does one a library marks `pub`, nor any in a program that looks at its types' members with `members()` or `has_member` (14.32).
- A **method** without `pub` can be called anywhere in its own package, but not from another package, on a value (`o.tax()`) or on the type (`Order.blank()`). So a package's modules can share helper methods without making them part of what it offers. The `pub` methods of a `pub(out)` type are offered to other packages too; fields stay `pub` or private. A method an interface asks for (2.5) can be called wherever the interface can, `pub` or not.
- **`pub(read)`** before a record's field: other modules read it, but only the module that declares its type changes it, so that module keeps the type's invariants. Elsewhere, assigning it, changing it in place (`a.history.push(x)`), passing it to an `inout` parameter, setting it with `with`, or making a record of the type is a compile error that says so. Its own module, and an `extend` of the type in its package, use it as any field.

  ```kavach
  pub type Account {
      pub(read) balance: Decimal     // others read it; only this module changes it
      pub owner: String
  }
  ```

- A record with a private field can be **created only in its own module**. Other modules call a `pub fn` there that makes one, so the module keeps control of what its private fields hold. One whose fields are all `pub` can be made wherever its type can be named, in another package too when the type is `pub(out)`. Reading one from outside data counts as creating it: `json.decode<T>`, `cli.parse<T>` or `ask<T>` of such a type, or of a type that holds one, is a compile error outside its module (2.12), and so is one with a `pub(read)` field.
- A module constant marked `pub` (`pub const width = 640`, 1.13) is read from other modules as `module.width`, or named in `use`; one without `pub` stays in its module. Files other than the entry file may have module constants, but no other statements.
- An `extend` of a type (2.5) in another module of the **same package** counts as the type's own module: it may read, change and build the type's private fields, so a type's methods can be spread over files without making its fields `pub`. An `extend` in another package sees only `pub` fields.

```kavach
pub type Invoice {
    pub id: Int
    pub total: Decimal
    internal_note: String          // private field
}

pub fn create(order: Order) -> Invoice { … }
fn round_total(x: Decimal) -> Decimal { … }    // private
```

```kavach
// src/lib.kav of the library `invoices`
pub(out) fn parse(text: String) -> Invoice { … }   // other packages too: never "unused"
pub(out) const version = "1.2"
pub fn tokenize(text: String) -> [Token] { … }     // this package: warned when it uses none
fn helper() { … }                                  // this module: warned when unused
```
