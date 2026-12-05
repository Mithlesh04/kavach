# 0179. The `Unknown` type: any value in, nothing out until checked

- **Status:** Accepted (a maintainer chose 2026-12-06)
- **Date:** 2026-12-06
- **Changes:** new spec [2.23](../spec/02-types/23-unknown.md); a line each in [2.1](../spec/02-types/01-built-in-types.md), [2.15](../spec/02-types/15-interface-values.md), [4.3](../spec/04-control-flow.md#43-match) and [14.32](../spec/14-standard-library/32-reflect.md)

## Context

Some code holds values whose type other code decides: a cache, an event's payload, a plugin's settings, a list of mixed values passed through a library. Kavach is statically typed (decision [0002](0002-static-types-with-inference.md)), and each tool it has for this covers part of the need:

- **Inline unions** (2.6) hold one of a few types, all listed where the type is written. A library can't list the types its users will choose.
- **`Json`** (2.12, decision [0019](0019-json-values.md)) holds any JSON-shaped value. Putting a value in turns it into JSON, so a `Decimal`, a `Date` or a record loses its type, and a function can't go in at all.
- **Generics** (2.9) work on any type, but one type per call: a `[T]` can't hold an `Int` and a `String` together.
- **Interface values** (2.15, decision [0029](0029-interface-values.md)) hold any type that implements the interface. A type must implement it first, and built-in types like `Int` don't implement a program's own interfaces.
- **`reflect.type_of`** (14.32) and **`is`** (decision [0149](0149-is-checks-a-type.md)) already tell types apart while the program runs, for inline unions and interface values. So values already carry their type where it is needed.

TypeScript has two such types. `any` turns type checks off: anything can be done with the value, and mistakes show up only when the program runs. `unknown`, added later to fix this, takes any value but allows nothing until the code checks its type.

## Decision

A maintainer chose (2026-12-06) to add `Unknown`, like TypeScript's `unknown` and not its `any` (spec 2.23):

1. **Any value goes in** where an `Unknown` is expected, with nothing written. It keeps its whole type, generic arguments included. An inline union's value and an interface value go in as what they hold.
2. **Nothing comes out on its own.** An `Unknown` never fits where another type is expected. Fields, methods, operators, calls and conversions are compile errors whose help line names `is` and `match`.
3. **What works without a check:** `is` and `match` with type arms (and `_`), `==` and `!=` (same type and equal values), printing as the value prints, `reflect.type_of`, keeping it in variables and collections, as a dict key or set item too, and `json.of`.
4. **Checks are exact:** `x is T` and `n: T =>` compare `T` with the type the value went in with, and narrow to it. A function's `uses` limit is part of its type, so a check can't widen what a function may use.
5. **Never inferred.** `Unknown` is used only where it is written.
6. **Secrets stay secret** (8.7): an `Unknown` made from a secret is secret, and so is what a check takes out of it.
7. **JSON:** `json.of` writes the value inside; decoding into a type that holds an `Unknown` is a compile error that says to use `Json`.
8. **The name is `Unknown`,** not TypeScript's `unknown`: Kavach writes types in `PascalCase` (1.5), as `Json` and `Bytes` are, and `unknown` is already a parameter name (`json.decode(…, unknown: JsonUnknown.Ignore)`, 2.12).

## Consequences

- A library can hold and pass on values of any type, and the code that uses them must check their type first. Mistakes stay compile errors, as everywhere else in Kavach.
- Each `Unknown` carries its value's type while the program runs, as inline unions and interface values do. It costs a little memory and a step to reach the value, so a list of `Unknown` is slower than a list of one type. Code that knows its types keeps using them.
- The checker gains a type that fits everywhere as a target and nowhere as a source, and narrowing on it, reusing what `is` does for inline unions. Both engines need the type carried at run time for every type, generic ones included, and an exact comparison of types.
- Secret tracking (8.7) and the data labels that follow its rules (decision [0171](0171-data-labels.md)) need nothing new: they follow expressions, not types.
- Open in the spec: checking against an interface (`x is Describe`), checks that ignore item types (`x is [_]`), whether an `Int?` holding a number passes `x is Int`, and `has_member` on the held value.

## Alternatives considered

- **No new type.** Programs would use `Json`, an inline union, or an interface of their own. `Json` loses types and can't hold functions; a union can't be listed by a library; an interface needs every type to implement it, which built-in types can't. Each workaround adds code and loses information.
- **An `any` that allows everything, checked while running.** Easy to write, as in TypeScript's `any`, Python and JavaScript, but a misspelled field or a wrong method becomes a crash in production instead of a compile error. That is the class of bug Kavach's static types exist to remove (decision 0002), and the value doesn't say where the check should go. TypeScript itself added `unknown` because `any` hid such mistakes.
- **Inferring `Unknown`** where branches or arguments give different types, as some languages infer `Object`. A typing mistake would then compile and fail later. Writing it keeps every use deliberate.
