# 0212. Hot reload when a record's fields change

- **Status:** Proposed (built 2026-12-09; for a maintainer's review)
- **Date:** 2026-12-09
- **Changes, once accepted:** spec [10.5](../spec/10-modules-and-packages/05-command-line.md) ("A record type's fields may change"); `compiler/driver/src/hot_changes.rs`; `compiler/interp/src/hot.rs`, `hot_fields.rs`

## Context

`kavach run --hot` (spec 10.5) swaps changed function bodies into a running program, keeping its values. Any other change runs the program again from its start. The most common such change while working on a game is a field added to a record (`hp` on `Player`), or one removed: the level and the player are lost each time.

## Decision

- **Fields matched by name.** When the only changes beyond function bodies are record types' fields added or removed (or moved), the interpreter keeps the program's values: each value of such a type gets each added field and loses each removed one.
- **A new field needs a default** (`hp: Int = 100`). The default is worked out once, at the change, in the new code. A field added with no default runs the program again, saying so, as the values have nothing to put there.
- **Anything else about the type** (a field's type, an invariant, a method's signature, a union's variants) runs the program again, as before.
- **When the values change:** at the change, every value the running task holds (its variables, module constants, `provide`d values, the call's arguments, and what they hold: lists, maps' values, tuples, records, shared values) is changed at once. A value reached in no other way (a lambda's kept values, another task's values, a map's keys) is not changed: reading an added field from it gives the field's default.
- **Code already running** (the loop in `main`) uses the fields it was written with. Reading or setting a field the change removed runs the program again, naming the field.
- **Native code** runs the program again when a record's fields change, as each value's fields are at places fixed when it was compiled.

## Consequences

- A game keeps its level and its window while its records gain fields.
- Printing or comparing a value the change didn't reach (one only a lambda made before the change keeps) shows its old fields.
- Native hot reload ([decision 0211](0211-native-hot-reload.md)) still restarts on these changes.

## Alternatives considered

- **A conversion function the program writes** (old value to new): any change could keep the values, but it is code to write for each change, and a new language feature for a tool used while working on a program.
- **Changing values only when they are read:** no walk over the values at the change, but equality, printing, JSON and patterns would each need to know about old values.
