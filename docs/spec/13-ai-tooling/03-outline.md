# 13.3 Signatures are the summary: `kavach outline`

`kavach outline <place>…` (`kavach o`) prints a module without function bodies: types, signatures, contracts, examples and doc comments. A place is a file, a module, one declaration or a folder (13.13).

```kavach
/// Sum of all paid orders.
pub fn total_paid(orders: [Order]) -> Decimal
    example total_paid([]) == 0
{ … }
```

Because Kavach signatures carry errors, capabilities and contracts, the outline is enough to call the code correctly. It is typically **5–15% of the file's tokens**.

`--short` leaves out doc comments, contracts, examples and the `use` lines, and gives each declaration one line, after its first and last line. A folder is always answered this way, file by file:

```
kavach o src/orders.kav --short
3-8 type Order
12-14 fn total_paid(orders: [Order]) -> Decimal
```
