# 0241. Counts per key, first rows and `Float32` keys on the GPU

- **Status:** Proposed (2026-12-10); built 2026-12-10
- **Date:** 2026-12-10
- **Changes:** spec [15.5](../spec/15-gpu/05-grouping-and-tables.md); builds on [0240](0240-grouping-on-the-gpu.md)

## Context

Decision 0240 built a sum per key on the GPU: one kernel over a hash table in GPU memory, whose slots keep each key's smallest place. Spec 15.5 also runs `count_by`, `unique`, `unique_by`, and `g.len()` and `g.count(test)` per key, on the GPU, and takes `Float32` keys. These need the same keys in the same order as the CPU, and `Float32` keys need the first item's own `-0.0` or `0.0` (spec 2.2).

## Decision

1. **The same table, other jobs.** A slot keeps the key and its smallest place, as in 0240, then what the job needs: a sum, one 64-bit count (`count_by`, `g.len()`, `g.count(test)`), or nothing more (`unique`, `unique_by`). One kernel writer and one table reader serve all of them.
2. **First rows are places.** `unique` and `unique_by` give the place of each key's first row; the CPU takes those rows from the list, in order, as `filter` of records does (0240). So the rows are the list's own, whatever their bits.
3. **A count per key is one pass on the CPU too.** When the GPU gives none, `g.len()` and `g.count(test)` per key run as one loop over the rows with a count for each key, so no groups are made, as a sum per key does.
4. **`Float32` keys are one word for both zeros and one for every NaN.** The slot keeps the smallest place whose key is `-0.0` as its last word. When that is the key's smallest place, the key is `-0.0`; otherwise `0.0`. NaN keys print alike, so one NaN word serves.
5. **Tuple keys come later.** A key of more than one word can't be claimed with one compare-and-exchange. Claiming a slot and then writing the key's other words makes other numbers wait for the writer, and a GPU doesn't promise that a waiting number lets the writer run. Packing small tuples into one word, or sorting by key, are the ways to look at next.
6. **`var` and `std` stay on the CPU for now.** Their squared differences are `Float`s, each rounded once before the exact sum (14.2). A GPU has no 64-bit floats, so it can't give the same bits without working them out by hand.

## Consequences

- `hits.count_by(.sensor)`, `hits.unique_by(.weight)`, `rows.unique()` of numbers, and `g.len()` and `g.count(test)` per key run on the GPU with the CPU's results, on lists and tables, with keys of the four types.
- Results still come back to the CPU, and `KAVACH_GPU=check` runs these calls on the CPU only (0240).

## Alternatives considered

- **A kernel of its own for each method.** More code for the same table walk; the job is a few lines of the one kernel.
- **The GPU gathers the first rows.** Faster when rows stay on the GPU, but only for rows that fit a `map`'s words; places work for every row (0240's reason).
- **Keep the first `Float32` key's bits in the slot.** Needs an atomic write of two words at once (place and bits); the place of the first `-0.0` needs one more atomic maximum.
