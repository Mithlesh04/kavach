# 0308. Own types named `Shared` and `Channel`

- **Status:** Accepted
- **Date:** 2026-12-16
- **Changes:** spec [1.15](../spec/01-basics/15-reusing-names.md), and [0288](0288-names-you-may-reuse.md), where both were basic types

## Context

[0288](0288-names-you-may-reuse.md) lets a file declare a type of its own with a built-in type's name, such as `Task` or `List`, and refuses the basic types, which every other file's signatures rely on. It counted `Shared` and `Channel` as basic. A TV guide, a chat app and a mixer desk each have channels, and no reader takes `type Channel { name: String }` in such a file for Kavach's.

## Decision

`Shared` and `Channel` follow `Task`'s rule, with nothing added. In the file that declares one, the name is that file's type. In every other file it is Kavach's, and the program's is `tv.Channel`.

## Consequences

- A file with its own `Channel` can't make a built-in channel, as a channel is made by its type's name (`Channel<Int>(capacity: 2)`), where a task is made by `spawn`. It can use the ends of one it is given, as `Sender` and `Receiver` are names of their own. The same goes for `Shared(0)`. An error there says which type the name means, and where to make the built-in one.
- The basic types are now the numbers, `Bool`, `Char`, `String`, `Bytes`, `Unknown` and `Self`.

## Alternatives considered

- **Keep both refused.** Rejected: `Channel` is an ordinary word in many programs, and a wrong type there is found by the type checker, as for `Task`.
- **A way to write the built-in one in that file** (`kavach.Channel`). Rejected, as in 0288: one more form for a rare need that a second file meets.
