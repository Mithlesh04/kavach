# 2.26 Column layouts

A list of records keeps each record's fields together, one record after another. A record type that implements `Columns` is kept field by field instead, in every list of it: all the `x` values one after another, then all the `y` values, and so on. This is what C++ programmers call *struct of arrays*.

```kavach
type Particle: Columns {
    x: Float
    y: Float
    vx: Float
    vy: Float
    life: Float
}

let ps = [
    Particle(x: 0.0, y: 0.0, vx: 1.0, vy: 2.0, life: 1.0),
    Particle(x: 5.0, y: 5.0, vx: -1.0, vy: 0.0, life: 0.5),
]
for i in 0..ps.len() {
    ps[i].x = ps[i].x + ps[i].vx * 0.5
    ps[i].y = ps[i].y + ps[i].vy * 0.5
}
print(ps[1])              // Particle(x: 4.5, y: 5.0, vx: -1.0, vy: 0.0, life: 0.5)
```

A loop that reads or changes a few fields of many items (particles, bodies in a physics step, the rows of a table) then reads only the memory those fields are in, and the processor can work on several items at once.

**The same results.** `Columns` changes only where the fields are in memory. A list of a `Columns` type is an ordinary list (`[Particle]`), and an item taken out of it is an ordinary record: indexing, `push`, `for`, sorting, printing, comparing, JSON, passing it to a function or a task, and `gpu fn` (15) give what they give for any other record. The interpreter and native code give the same results with it and without it.

**Which types.** Only a record whose fields are all plain values can be `Columns`: numbers other than `Decimal` and `BigInt`, `Bool` and `Char`, the values a list keeps in place (6.1). A union, or a record with any other field (text, a list, an optional, another record, a type parameter), is a compile error that names the field:

```kavach
type Named: Columns {
    x: Float
    name: String          // error: a field of a `Columns` record is a number, `Bool` or `Char`
}
```

**Written on the type.** `Columns` goes where the type is declared, so every list of the type, in every module, is kept the same way. `extend Particle: Columns` is a compile error.

**Not with `Drop`.** Each value of a type that implements `Drop` is an object of its own, kept until its `drop` runs (6.1), so a type can't implement both.

**Every list of it.** The layout applies to every list of the type: `[Particle]`, a list with `len` or `max` (2.2), and `Ring<Particle>`. A single record, a record in a dict or a set, or a record in another record's field is kept as any record is.

**A choice, not the default.** Taking an item out whole (`const p = ps[i]`) or putting a record in whole (`ps.push(p)`) gathers or spreads its fields over the columns, which costs more than with rows. So rows stay the default, and `Columns` is chosen per type where a profile (14.12) shows loops over a few fields.

*Built so far:* both engines accept `Columns` and check the rules above. Lists of a `Columns` type are still kept by rows, which gives the same results. *Not built yet:* the column layout in native code ([decision 0218](../../decisions/0218-column-layouts.md)).

## Open questions

- **Text fields and nested records** (for a maintainer's review): a column of text, kept as a list of text is (16 bytes an item), and a plain record as a field (`pos: Vec3` as three columns). Both are compile errors today.
- **Distinct types over numbers** (2.21) as fields: a compile error today, since a distinct type is a record.
