# 0284. An added method needs its module

- **Status:** Accepted (points 1 and 5, a maintainer accepted the recommendation on 2026-12-16); points 2 to 4 are for a maintainer's review
- **Date:** 2026-12-16
- **Changes:** spec [2.5](../spec/02-types/05-methods.md)

## Context

`extend String { pub fn shout(self) … }` in one module made `"a".shout()` work in every file of the program, whether the file used that module or not. So a reader couldn't find where `shout` comes from by looking at the file's `use` lines, and taking out a `use` in one file could break another. Two `extend`s that gave a type the same method were accepted, and one of them won.

## Decision

1. A method an `extend` adds in another module is there only in files that `use` that module. Elsewhere the call is a `no-method` error that names the module to use.
2. When the file that declares the type uses that module, the method belongs to the type, and is there wherever the type is. A type's methods can then be spread over files (10.1) without every user naming each one.
3. A package's added methods come with any `use` of the package: how it splits its files is its own business.
4. The standard library's added methods stay there for every program.
5. `extend` never replaces: a name the type already has is a `duplicate` error, wherever the two are written. Two modules can't both add `shout` to `String`, even when no file uses both.

## Consequences

- Every name in a file leads to a `use` line or to the type.
- A program whose files relied on another file's `use` gets an error that says what to add.
- Two packages that add one name to a built-in type can't be used together until one renames its method.

## Alternatives considered

- **Methods everywhere, as before:** less to write, but a call's meaning depended on files the reader wasn't shown.
- **Only point 1, with no exception:** every user of a type would have to know which of its files holds which method.
- **The same name twice, chosen by `use`, as Rust's traits allow:** the same call would mean two things in two files.
