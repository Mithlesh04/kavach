# 0218. Column layouts: `type Particle: Columns { … }`

- **Status:** Proposed (the marker was chosen by a maintainer on 2026-12-08; the layout's design below is for a maintainer's review)
- **Date:** 2026-12-09
- **Changes:** spec [2.26](../spec/02-types/26-column-layouts.md); to-do step 2, item 7, part (3), and step 7, item 3, part (11)

## Context

Native code keeps a list of plain records *flat*: the fields of each item one after another in the list's buffer, with no object per item ([flat lists](../architecture/flat-lists.md)). That is the right default: an item read whole is one run of memory. A game's particle update, a physics step or a table's column sum reads two or three fields of every item, though. With rows it still pulls every field of every item through the cache, and the processor can't load the same field of four items with one instruction. C++ engines write such data as *struct of arrays* by hand.

Two ways to ask for it were on the table: (a) a marker on the type, `type Particle: Columns { … }`; (b) a marker on the list, `[Particle; columns]`. A maintainer chose (a) on 2026-12-08: one marker, and every list of the type is kept the same way, so a list can be passed anywhere a `[Particle]` goes without a conversion.

## Decision

1. **`Columns` is a built-in interface with no methods** (spec 2.26), written on the type's declaration, like `Drop`. It changes only the layout: results never change, in either engine.
2. **Only records of plain fields** (numbers other than `Decimal` and `BigInt`, `Bool`, `Char`): the fields a flat list already keeps in place. Not with `Drop`, not through `extend`. Each is a compile error.
3. **The layout in native code** (built 2026-12-10). A list of a `Columns` type keeps `cap × width` words: field `k` of item `i` is word `k × cap + i`, so each field is one column, `cap` items long. Length and capacity still count items, so `len()` and bounds checks don't change.
   - **Generated code** finds a field at `ptr + (k × cap + i) × 8`. `push` with room stores each field in its column; growing moves each column to its place in the larger buffer. A `for` variable's view of an item (flat lists' *view*) steps by `cap × 8` from one field to the next instead of by 8.
   - **One field changed is one store:** `xs[i].x = v` writes only `x`'s column. `sroa` (`compiler/passes/src/sroa.rs`) leaves such a change as it is, instead of reading the item out and storing it back whole, which would write every column.
   - **No limit of 8 fields**, the limit of a flat list by rows: a column costs nothing when a loop doesn't read it.
   - **The run-time library** speaks rows to its generic code: making a list from words takes rows and lays out columns, and printing, comparing, JSON, sorting, slices, copies, sending to a task and the GPU's upload read rows (`flat::rows`). Setting, swapping and cutting items address the columns in place.
   - **A ring** of such a type has no window: a push onto a full ring moves each column down one item.
   - **The GPU** takes such a list one object an item, as it takes records of more than 8 fields (`flat::row_width`): never kept on the GPU between runs, for now.
   - **Which types:** `Shape::Record` has a `columns` flag, read by `kavach_kir::columns(shapes, list)` next to `flat_width`.
4. **Order of work.** The spec, the marker and its checks came first; the layout followed T-G-28 (small records kept as plain values), whose LLVM paths that read and store flat items field by field (`records.rs`, `stmt/raw.rs`) it uses.

## Measured

Build server (Linux, other jobs running), one core each (`taskset`), best of 9 in 3 rounds, LLVM build, `benchmarks/math` `particles`: Kavach by columns 442 ms, by rows 635 ms; C++ (`g++ -O2`) struct of arrays 384 ms, array of structs 714 ms. Same output (709300) from all four.

## Consequences

- A loop over a few fields of many items reads only those columns, and LLVM can vectorize it (the target: a particle update benchmark faster than with rows).
- Taking an item out whole, or putting one in, gathers or spreads it over `width` columns: slower than rows. So rows stay the default, chosen per type.
- Every place in the run-time library that reads a flat list's words must read rows through one function, and every fast path in both backends must know the layout: a larger change than packed lists were.

## Alternatives considered

- **A marker on the list** (b): a `[Particle; columns]` is a different type from `[Particle]`, so passing it to a function written for `[Particle]` needs a conversion, or every function becomes generic over the layout.
- **The compiler choosing the layout:** it can't see every loop over a list (other modules, tasks, the GPU), and a wrong guess makes reading items whole slower without a word in the source.
- **Blocks of rows and columns (AoSoA):** columns of 4 or 8 items, block after block. It keeps an item's fields closer and grows without moving columns, but every item's address needs a division and a remainder by the block size, and a loop over the list walks two levels.
