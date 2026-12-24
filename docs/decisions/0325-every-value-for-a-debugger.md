# 0325. Every value for a debugger, as its text

- **Status:** Accepted (a maintainer, 2026-12-24)
- **Date:** 2026-12-24
- **Changes:** spec [10.5](../spec/10-modules-and-packages/05-command-line.md); builds on [decision 0322](0322-a-build-for-a-debugger.md)

## Context

A build for a debugger (`kavach build --debug`, decision 0322) showed numbers, `Bool`, `Char`, and the first 127 bytes of text, from a copy on the stack. Lists, maps, records, unions and optionals didn't show: they live in objects whose layout is the runtime's own. Parts of it are fixed (a record's fields follow a 24-byte header), but a map is a hash table, text is a Rust enum, and a union's fields depend on its case.

## Decision

- In a `--debug` build, each variable that holds an object (text, a list, a map, a set, a record, a union, an optional, a tuple and the rest) has a slot beside it that points to the value's text, ended by a zero byte. The symbol file describes the variable as that C text, so every debugger shows it with nothing to install.
- The runtime's `kv_debug_show` writes the text each time the variable is given a value. Text is shown as it is, in full. Any other value is shown as `print` writes it inside a list (spec 1.11): `[3, 4, 5]`, `{"soda": 2}`, `Item(name: "muffin", price: 2.5)`, `Circle(radius: 1.5)`, `none`, `7`. A type's own `Display` isn't run, as the program's code doesn't run inside a store; `secret` fields show as `<secret>`.
- The runtime keeps each text by the slot's address, per thread. A slot's next text frees its last one. A frame that returned leaves its texts until a later frame uses the same places on the stack, so the memory taken is bounded by the stack's size, not by the number of calls.
- A value moved out of a variable at its last use leaves the variable showing its last value.

- 2026-12-24: built: a variable or parameter that holds a secret (spec 8.7), a number too, and a list `map` makes from secrets, shows as `<secret>`; no text is made from its value, and an optimized build doesn't describe it (`variables.rs`, `MadeFacts::secret_vars`, test `a_build_for_a_debugger_shows_no_secret`).

## Consequences

- In VS Code, in gdb, LLDB and Visual Studio's debugger, every variable of a `--debug` build shows its value on one line.
- A value doesn't open as a tree: a list's items, or a record's fields, are parts of its one line of text.
- A `--debug` program renders a value's text each time it is stored: a loop that stores a big list again each round runs slower, in proportion to the list's size.
- Not yet: a value changed in place, without a store (some changes to text), shows its old text until it is stored again.

## Alternatives considered

- **Describe the objects in the symbol file** (DWARF on Linux, CodeView on Windows). Records and lists could be, but a list's length is read from the object, which CodeView can't describe; a map's table and text's enum have no fixed layout; and a union's fields by its case need DWARF's variant parts, which CodeView lacks.
- **Pretty printers for gdb and LLDB (Python) and a natvis file for Visual Studio.** Values would open as trees, but three scripts in three languages must follow the runtime's layout, and natvis can't call the runtime to read a map or text.
- **Text in a fixed buffer on the stack, as decision 0322 had.** No memory to free, but long text shows cut, and a list's text has no useful fixed size.
