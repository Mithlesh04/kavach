# 0201. `if` and `for` inside list literals

- **Status:** Accepted (a maintainer's choice, 2026-12-08; points marked below are for a maintainer's review)
- **Date:** 2026-12-08
- **Changes:** spec 2.2 (a new part at its end)

## Context

The native UI framework a maintainer plans writes a screen as nested calls with lists of children (to-do step 7 item 2, ask 12). Children that show only sometimes, or one per row of data, need code around the call today: a `let` list, `push` in an `if` or a `for`, then the call. A maintainer chose (2026-12-08) markup in two stages: first `if` and `for` inside list literals, then HTML-shaped tags lowered to the same calls. No macros (decision 0108). This record is stage 1's first part.

## Decision

- **An item of a list literal may be an `if` or a `for`** (spec 2.2): `[header, if signed_in { avatar }, for item in items { row(item) }]`. An `if` gives its branch's item, or none when its condition is false and it has no `else`; a `for` gives one item a round. Items come in the order written.
- **The body is a plain block, whose last line is the item.** Lines before it run as in any block. That last line may be an `if` or a `for` again, giving its items (nesting). `if let`, `else` and `else if` work as in a plain `if`. This keeps "an `if` gives 0 or 1 items" from the to-do, with one item a round for a `for` (for a maintainer's review: several items a round, `for x in xs { a(x), b(x) }`, is not built; a nested `for` over a list gives them meanwhile).
- **Every item has the list's item type**, checked as a plain literal's items are, against the expected type when there is one.
- **`break` and `continue` can't leave the list's `for`** (a compile error, `wrong-place`): a round gives an item, so leaving it half-way has no clear meaning. A loop inside the body uses them for itself. A `for` here takes no label and no `on cores` (for a maintainer's review).
- **In the compiler**, the parser makes a list with such items a node of its own (`ListOf`), with a `for` item (`ItemsFor`) and, for an `if` with no `else`, an `else` that gives no item (`NoItem`). The checker checks an item `if` as a plain `if` whose missing `else` has the type `Never`, so narrowing and `if let` work unchanged. The interpreter runs the items in order; lowering turns the list into an empty list, then a `push` for each item, inside statement `if`s and `for` loops, so the native backends see no new form.

## Consequences

- A UI tree's optional and repeated children are written where they go, in any list, not only for UI.
- The list's length is known only while running, so where a limited list type is expected it is made with `try`, as a plain list is.
- The formatter and the editor colours learn the form in a second step; the formatter already leaves it as written. The spec's conformance tests give the same output under `kavach run` and `kavach run --native` (checked 2026-12-08 on Linux).

## Alternatives considered

- **Several items per round, separated by commas** (`for x in xs { a, b }`). It would make the body a list of items, not a block, so a `const` or a statement couldn't go there, and `if c { x } else { y }` would read differently inside a list than outside. Left for later; nesting covers it.
- **A spread** (`[a, ...rest]`). Useful, but a separate feature, with its own questions (dicts, sets); not asked for in stage 1.
- **Writing it as a lambda call** (`items.map(row)` plus `+`). Works today, but a condition in the middle of a list needs `(if c { [x] } else { [] })` and a `+` on each side, which is what this replaces.

- **Built 2026-12-09:** the formatter and the VS Code colours learned the form (branch ui-26); native code needed no change.
