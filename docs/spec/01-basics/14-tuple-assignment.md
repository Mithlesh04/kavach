# 1.14 Tuple assignment

One `=` can set several places, written as a tuple (2.3) on each side. Every value on the right is worked out first, then each place on the left is set, left to right: the one exception to the left-to-right order of [3.10](../03-functions.md#310-the-order-things-are-worked-out-in). So two places swap with no temporary variable, as in Python and Go.

```kavach
let a = 1
let b = 2
(a, b) = (b, a)                          // a is 2, b is 1

let xs = [10, 20, 30]
(xs[0], xs[2]) = (xs[2], xs[0])          // [30, 20, 10]; `xs.swap(0, 2)` does the same (2.2)

let p = Point(x: 1, y: 5)
(p.x, p.y) = (p.y, p.x)                  // Point(x: 5, y: 1)

let low = 0
let high = 0
(low, high) = bounds(scores)             // any tuple value works on the right
```

- Each place is one that `=` can set alone (1.4, 1.8): a `let` variable, or a field, item, dict entry or tuple field of one. A `const` or a parameter among them is the same compile error as for `=`.
- The right side has one value for each place: a tuple written out, or any value whose type is a tuple. Another number is a compile error that gives both numbers, and each value must fit its place, as for `=`.
- Each variable is named once: `(a, a) = (1, 2)` is a compile error (`duplicate`, 13.6), as only the last value would stay.
- Tuples nest on both sides: `((a, b), c) = ((b, a), c)`.
- The places are set in order, each worked out when it is set, as in Python: `(i, xs[i]) = (1, 9)` sets `i` first, so `xs[1]` becomes 9.
- A `let` set by a tuple assignment of known values stays known (1.8), as with `=`: after `(low, high) = (1, 127)` on two `Int8`s, `high + 1` is the compile error of an overflow.
- Only `=` sets several places: `(a, b) += (1, 1)` is a compile error that says to write each on its own line.
- An item of a program's own type is a place too: `grid[k]` through `IndexSet` (2.16) is set, when its turn comes, as `grid = grid.index_set(k, v)` is. So `(row[0], row[1]) = (row[1], row[0])` swaps two items of a `Row`. With several `IndexSet`s, the value's type chooses, as for `=`.
- Python writes it without parentheses, `a, b = b, a`. In Kavach that is a compile error that shows the form with them, and `xs.swap(i, j)` for two items of a list.
