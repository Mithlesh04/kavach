# 0185. Types made from other types: `without`, `only` and `partial`

- **Status:** Accepted (a maintainer chose 2026-12-06: without/only on records and inline unions, partial with `with`). The exact syntax is for a maintainer's review.
- **Date:** 2026-12-06
- **Changes:** new spec [2.24](../spec/02-types/24-types-made-from-types.md); a line each in [1.6](../spec/01-basics/06-keywords.md), [2.4](../spec/02-types/04-records.md) and [2.14](../spec/02-types/14-anonymous-records.md)

## Context

Programs often need a type that is another type with a few changes: a user without its password for an API response, only the columns a query selects, the fields a client may send to update a record, the errors a function passes on after it handles one of them. Written out by hand, such a type drifts: a field added to `User` is missing from every copy of its shape.

TypeScript makes these types from the first one with its utility types: `Omit` and `Pick` keep some fields, `Exclude` and `Extract` keep some members of a union, `Partial` and `Required` make every field optional or required, `ReturnType` and `Parameters` read a function's types, and `Awaited` and `NonNullable` unwrap a promise and a nullable type. `Readonly` and `Record` are already in Kavach: `Frozen<T>` (2.20, decision [0141](0141-freeze.md)) and the dict type `{K: V}` (2.2).

What Kavach already has, which these forms build on:

- **Anonymous records** (2.14, decision [0028](0028-anonymous-records.md)) match structurally, so a shape made from a record needs no name of its own.
- **Inline unions** (2.6) list member types, and a union with fewer members already fits one with more.
- **`with`** (2.4) copies a record with some fields changed.
- **JSON decoding** (2.12) refuses fields a type doesn't have (decision [0096](0096-unknown-fields-are-refused.md)), and reads a missing optional field as `none`.

## Decision

A maintainer chose (2026-12-06) three of TypeScript's groups. The words below are this record's proposal, for a maintainer's review (spec 2.24):

1. **`without` and `only` on records** (`Omit`, `Pick`). `User without password, token` and `User only id, name` are anonymous records (2.14) with those fields left out or kept. A name the record doesn't have is a compile error. No methods, invariants, interfaces or defaults come along; a `secret` field stays secret. The values: `u.without(password)` and `u.only(id, name)`. A whole `User` doesn't fit a smaller shape on its own, so the place where a field is dropped is always written.
2. **`without` and `only` on inline unions** (`Exclude`, `Extract`): `(A | B | C) without A`, `Item only A, B`. The main use is error types: `! LoadError without FsError` for a function that handles file errors and passes on the rest. Unions declared with variants wait (Open questions in 2.24).
3. **`partial`** (`Partial`): `partial User` has every field one that may be left out, `name?: T`. `x with changes` applies such a value: each field `changes` holds a value for is copied into `x`, and a field that is `none` keeps its old value. JSON decoding reads a missing field, or a `null`, as `none`.

The words are written in plain English and read aloud: "a user without password", "partial user". The same two words, `without` and `only`, work on records and on unions, as the idea is the same: keep less of a type. `partial` goes before the type, as `distinct` does (2.21).

Where a `,` could end the type, a form naming two or more puts the whole type in parentheses, as `uses (Net, Db)` does in a function type (decision [0085](0085-function-types-with-errors-and-uses.md)).

## Consequences

- Shapes made from a record stay in step with it. A field added to `User` shows up in `User without password`, and a removed one is a compile error where a form names it.
- A field dropped with `without` is gone from the value, a stronger promise than `secret` for what an API sends out.
- A patch endpoint is a few lines: decode a `partial` type, then `user with changes`, with the type's invariants checked again.
- Three new contextual words (1.6), keywords only in a type. `without` and `only` as methods are ordinary methods, and a type's own method of that name wins.
- The checker gains three type forms worked out when compiling, and `with` taking a value. Both engines need the two methods and the new `with`. Nothing changes while the program runs: the results are anonymous records and inline unions, which exist already.
- Anonymous record types gain fields that may be left out (`(id: Int, note?: String)`), as declared records have.
- A `partial` can't yet set an optional field back to `none`: `none` means "keep" (Open questions in 2.24).

## Alternatives considered

- **TypeScript's names as generic types:** `Omit<User, password>`, `Pick<User, id>`, `Partial<User>`, `Exclude<Item, Bool>`. Type arguments would then take field names, a new kind of argument, and the names say less when read aloud. `Frozen<T>` is a generic type because the value carries it while the program runs; these forms are only shapes. Writing a TypeScript name is a compile error whose help line shows the Kavach form, so people and AI coming from TypeScript find it.
- **Symbols,** such as `User - password` or `{...User, password?}`: short, but hard to read aloud and to search for, and `-` on a type looks like arithmetic.
- **`partial` after the type** (`User partial`): after a list of names it reads like one more name, `User only id, name partial`.
- **Other words for unions** (`except`, `exclude`): two more words for the same idea as on records.
- **A record fitting a smaller shape on its own**, as in TypeScript: shorter, but a field would be dropped where nothing in the code says so. Kept as an open question.
- **Not now; added if a program needs them:**
  - **`Required`** (every field required, as `complete User`): few programs need it, since a field that may be left out was made so on purpose. A word like `required` would also sit close to the `require` keyword.
  - **`ReturnType` and `Parameters`** (as `result of f` and `parameters of f`): generics already give them, as `fn retry<R>(f: fn() -> R) -> R`.
  - **`Awaited` and `NonNullable`** (the type inside a `Task<T>` or a `T?`): values already unwrap with `wait()`, `??`, `if let` and `is`, and generic code already has the `T`.
