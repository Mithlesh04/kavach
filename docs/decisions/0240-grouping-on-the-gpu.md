# 0240. Grouping and filtering rows on the GPU

- **Status:** Proposed (2026-12-10); first part built 2026-12-10; `Float32` keys and counts per key built 2026-12-10 ([decision 0241](0241-counts-and-first-rows-on-the-gpu.md))
- **Date:** 2026-12-10
- **Changes:** spec [15.5](../spec/15-gpu/05-grouping-and-tables.md), [14.34](../spec/14-standard-library/34-table.md#on-the-gpu); builds on [0135](0135-tables-and-grouping.md) and [0055](0055-gpu-results-stay-until-read.md)

## Context

Spec 15.5 says that grouping, sums per key and the table methods run on the GPU, with the CPU's results in the CPU's order. Nothing of it was built. The jobs used most on tables are filtering rows and adding up a column per key (`group_by(key).map_values(g => g.sum(f))`). A GPU has no ordered dict: thousands of numbers run at once, so "keys in the order first seen" and "panic at the same item" need a design.

## Decision

1. **A sum per key is one kernel over a hash table in GPU memory.** Each number works out its item's key and value with the two lambdas, then finds or claims the key's slot by compare-and-exchange (open addressing). The slot keeps the key, the smallest place of an item with that key (an atomic maximum of the place's complement, so a table of zeros is empty), and the sum. The CPU then sorts the slots by that place: that is the order first seen.
2. **Whole numbers add exactly, in two parts.** Each slot adds its items above zero, and the sizes of those below zero, into two 64-bit counts (two 32-bit words with a carry). If both parts fit the type, no running sum in any order leaves it, and the value is their difference. Otherwise the CPU runs the whole call again, in order, so a real overflow panics at the same item.
3. **`Float32` sums add exactly too.** Each value's 24 bits go into 18 counts of 16 bits each (64-bit counts again), placed by its exponent, with flags for NaN, the two infinities and "a value other than `-0.0`". The CPU feeds the counts, as exact `Float`s, into the same exact sum the CPU path uses (`ExactSum`), so the one rounding gives the same bits.
4. **Keys of `Int32`, `UInt32` and `Bool` first.** A `Float32` key needs the first item's own bits (`-0.0` or `0.0` first), which the table doesn't keep; tuples need wider slots. Both come later.
5. **A full table gives the call to the CPU.** The table has at most 16,384 slots; a key that finds none stops the kernel, and the CPU does the call. The result is the same.
6. **`filter` of records gives places.** The kernel tests each row and writes the places of the rows it keeps, in order, as `filter` of numbers writes its items (15.2). The CPU takes those rows from the list. So the GPU never writes rows back, and any record a `map` takes can be filtered.
7. **Tables go through their rows.** A table keeps its rows as a list (14.34), so its `filter` is the rows' `filter`, wrapped as a table again, and its sum per key reads the rows. When tables keep columns, only the columns the lambdas read will go.
8. **The same rule for when, as `sum` and `filter`:** only on items already in GPU memory, or with `KAVACH_GPU=on`. Copying a list over costs about what the CPU's pass costs.

## Consequences

- `hits.group_by(.sensor).map_values(g => g.sum(.energy))` and `hits.filter(.energy > 0)` run on the GPU with the CPU's results, on lists and on tables of number fields.
- A key that repeats in nearly every item makes many numbers add into one slot at once: slower than spread keys, still correct.
- A sum whose parts above and below zero don't fit, though its running sums would, runs twice (GPU, then CPU). Rare, and correct.
- Results come back to the CPU; they don't stay in GPU memory yet, and `KAVACH_GPU=check` runs these calls on the CPU only.

## Alternatives considered

- **Sort by key, then add each run of equal keys.** Exact and ordered, but several passes (a radix sort of keys and places) for what one pass does; kept in mind for `sort_by` and `median`.
- **Keys numbered on the CPU, sums on the GPU.** The CPU's hashing is the slow part of a sum per key; the GPU would save little.
- **Running sums per key in order, to panic at the same item on the GPU.** Needs a prefix sum per key: many passes, for a case that is rare. The CPU's second run gives the same panic.
- **The GPU gathers the kept rows itself.** Faster for rows that stay on the GPU, but rows that don't fit a `map`'s words (text) can't; places work for every row.
