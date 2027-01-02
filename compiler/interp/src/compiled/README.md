# compiler/interp/src/compiled

Function bodies compiled to closures, once for each body, so `kavach run` doesn't ask the same questions at every step ([interp-closures.md](../../../../docs/architecture/interp-closures.md)). What isn't compiled yet runs the tree walk, so the code is always complete and gives the same values, errors and drops.

| File | Job |
|---|---|
| `mod.rs` | The code type, the function and lambda bodies compiled so far (kept in `Tables`), running a body, and the tree walk's code as the fallback |
| `exprs.rs` | Expressions: names, literals, operators, chains of comparisons, `if`, blocks, `return` and field reads |
| `operands.rs` | Operators on variables and literals worked out where the values are, with no copies made |
| `forms.rs` | More expressions: items read by index, tuples and their parts, lists, maps, text with values in it, `-x` and `not x`, `match` and `if let` |
| `calls.rs` | Calls by name: a program's function, a built-in function, a record or variant made; every other call as `call_expr` |
| `methods.rs` | Method calls: a standard module's function, a type's own function, a method that changes its receiver in place, a method on a value |
| `found.rs` | Built-in methods found once for a call site, by the kind of its receiver: the catalog's op or a number's method |
| `assigns.rs` | Assignments to a variable and to an item of a list in a variable; a number changed by a number stored where it is |
| `patterns.rs` | `match` patterns: names, `_` and variants with patterns for their fields, tested with nothing copied, then bound |
| `stmts.rs` | Blocks and statements: `let`, expressions, `while`, `for` and assignments; the waiting `drop`s run as in `stmts.rs` |
| `tries.rs` | `try`, `catch` and `with { … }`, whose parts are compiled; the rest is in `../tries.rs`, which the tree walk uses too |
