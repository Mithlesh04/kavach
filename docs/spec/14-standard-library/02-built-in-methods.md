# 14.2 Methods of built-in types

Numbers (`Int`, the sized integers, `Float`, `Decimal`):

| Method | Gives |
|---|---|
| `x.abs()` | The absolute value; for integers, overflow panics (`Int` smallest value). For floats, `x` with its sign cleared, as C's `fabs`: `(-0.0).abs()` is `0.0` |
| `x.min(y)`, `x.max(y)` | The smaller or larger of the two; `NaN` when either is `NaN`, as IEEE 754 says |
| `x.clamp(lo, hi)` | `x` limited to `lo..=hi`; `NaN` when any of them is. `lo` above `hi` breaks its contract: a panic |
| `checked_add` and the others in 5.6 | `none` on overflow |
| `x.pow(n)`, `x.checked_pow(n)` | For whole numbers of a fixed size (`Int`, `Int8` … `UInt64`; not `Int<bits: n>` or ranged types, nor the rows below): `x ** n` (1.8), with `n` of `x`'s type. It panics when `n` is negative or the result doesn't fit; `checked_pow` gives `none` then: `2.pow(10)` is `1024`, `Int8(2).checked_pow(7)` is `none` |
| `x.is_even()`, `x.is_odd()` | For whole numbers of a fixed size, and `Int<bits: n>` and `UInt<bits: n>`: whether `x` is a multiple of 2, or not: `(-3).is_odd()` is `true`, `0.is_even()` is `true` |
| `x.count_ones()`, `x.leading_zeros()`, `x.trailing_zeros()` | For whole numbers of a fixed size, and `Int<bits: n>` and `UInt<bits: n>`, whose width is `n`, as an `Int`: how many of `x`'s bits are 1, and how many 0 bits come before its highest 1 and after its lowest 1, counting the type's width of bits, in two's complement for a negative `x`. For 0 the last two are the width: `UInt8(12).count_ones()` is `2`, `UInt8(12).leading_zeros()` is `4`, `UInt8(12).trailing_zeros()` is `2`, `(-1).count_ones()` is `64` |
| `x.div_floor(n)`, `x.mod(n)` | For whole numbers: division rounded down, and the remainder that goes with it, which has the sign of `n`: `(-7).div_floor(2)` is `-4`, `(-7).mod(3)` is `2`, where `-7 / 2` is `-3` and `-7 % 3` is `-1` (1.8). `n` of 0 panics, as for `/`; the smallest `Int`'s `mod(-1)` is 0, as its `% -1` is ([decision 0051](../../decisions/0051-number-and-text-defaults-keep-their-speed.md)) |
| `d.round(places)`, `d.round_even(places)` | For a `Decimal`: rounded to `places` digits after the point. `round` rounds a half away from zero, as `math.round` does (14.5): `2.345.round(2)` is `2.35`, `-2.345.round(2)` is `-2.35`. `round_even` rounds a half to the even digit, the accountants' rule, as `math.round(x, even: true)` rounds a float (14.5): `2.345.round_even(2)` is `2.34`, `2.355.round_even(2)` is `2.36`. A `Decimal` with fewer places is given back as it is. `places` below 0 breaks their `require places >= 0`: a panic, and a compile error when `places` is known while compiling (7.7): `price.round(-1)` |
| `x.text(places: n, thousands: mark)` | For every number type, and a `T: Number` (2.9): `x` as text for people, with `n` digits after the point and `mark` between each three digits before it (below). Either may be left out: `4.5.text(places: 2)` is `"4.50"`, `1234567.text(thousands: ",")` is `"1,234,567"` |
| `x.near(y)` | For floats: whether `x` and `y` are equal but for rounding: close by the one rule of close floats ([14.7](07-test.md#close-floats)) with its default tolerances: the same, within one billionth of the larger, or within `1e-12` of each other near zero. For `Float32`, with room for single precision: within one hundred-thousandth, or `1e-6` near zero. `NaN` is near nothing, and an infinity only itself. Other tolerances: `test.is_close(x, y, rel:, abs:, ulps:)` |
| `x.is_nan()`, `x.is_finite()`, `x.is_infinite()` | For floats: whether `x` is `NaN`; whether it is a number that is neither `NaN` nor an infinity; whether it is `inf` or `-inf`. `NaN` is the one value `==` never holds for, so `x == x` is `false` for it: `xs.filter(x => not x.is_nan())` leaves it out |
| `x.fract()` | For floats: `x - math.floor(x)`, the part above the whole number at or below `x`, as WGSL's `fract`, on the CPU and in `gpu fn`s alike: `2.75.fract()` is `0.75`, `(-0.25).fract()` is `0.75` |
| `x.bits()` | For a `Float`: its 64 bits in IEEE 754 form, as a `UInt64`, for binary formats (14.14) |
| `Float.from_bits(n)` | The `Float` with the IEEE 754 bits `n` (a `UInt64`) |

**Numbers as text for people** (a maintainer, 2026-12-16). `x.text(places:, thousands:)` writes a number the way a price or a report shows it. `String(x)` and `` `{x}` `` stay as 1.11 says: the form a program reads back. There is no form for this inside a template: write the call there, `` `{price.text(places: 2)}` ``.

```kavach
const price = 4.5
const users = 1234567
const total: Decimal = -1234567.895
print(price.text(places: 2))                       // 4.50
print(users.text(thousands: ","))                  // 1,234,567
print(total.text(places: 2, thousands: ","))       // -1,234,567.90
print(total.text(thousands: " "))                  // -1 234 567.895
print(users.text(places: 2))                       // 1234567.00
```

- **`places`** is how many digits come after the point, always that many: zeros are added, and a number with more is rounded a half away from zero, as `round` rounds it: `d.round(places)` a `Decimal`, `math.round(x, places)` (14.5) a float. A float is rounded from the exact value it holds, so `2.675.text(places: 2)` is `"2.67"` for a `Float` and `"2.68"` for a `Decimal`. With `places: 0` there is no point: `2.5.text(places: 0)` is `"3"`.
- **No `places`** keeps the digits `String(x)` gives. With `places`, a float is never written with an exponent: `1e21.text(places: 0)` is `"1000000000000000000000"`. Without it, one that `String(x)` writes with an exponent stays so, and has no thousands to part: `1e21.text(thousands: ",")` is `"1e21"`.
- **`thousands`** is any text, put between each three digits before the point, never after it. `""`, the default, puts nothing. The point is always `.`.
- **The minus sign** comes first. A number that comes out as zero has none: `(-0.001).text(places: 2)` is `"0.00"`, and `(-0.0).text()` is `"0.0"`.
- **`NaN` and the infinities** are `"NaN"`, `"inf"` and `"-inf"`, whatever the arguments.
- The result is a `String`, so a type's own limits don't apply: an `Int<range: 0..=100>` of 5 gives `"5.00"`, and a `Decimal<digits: 4, places: 2>` may be given more places, or be rounded up past its digits.
- `places` below 0 or above 1,000,000 breaks `require places >= 0 and places <= 1000000`: a panic, and a compile error when `places` is known while compiling (7.7).

```kavach
print(4.5.text(places: -1))     // error: always-fails
```

Other languages' `toFixed` and `toLocaleString` are `not-kavach` errors that name `text`. So are their other names for what Kavach has a method, a function or a form for: `xs.clear()` names `xs = []`, `d.items()` names `for (key, value) in d`, and `json.dumps(x)` names `json.stringify(x)`.

Text (`String`):

| Method | Gives |
|---|---|
| `len`, `is_empty`, `upper`, `lower`, `trim`, `repeat` | As their names say; `len` counts characters. `upper` and `lower` (and `title` and `capitalize`) follow Unicode's full case rules, the same in every language: `"straße".upper()` is `"STRASSE"`, so the length may change |
| `s.starts_with(part)`, `s.ends_with(part)` | Whether `s` begins, or ends, with `part`. An empty `part` is at both ends of every text: `"abc".starts_with("")` is `true`. Both take a `Char` too, as `contains` does: `line.starts_with('#')`, `path.ends_with('/')` |
| `s.split(sep)` | The parts of `s` between each `sep`, a `String` or a `Char`: `"a,b".split(",")` is `["a", "b"]`, and so is `"a,b".split(',')`. Empty text is one empty part: `"".split(",")` is `[""]`, as in Python and Rust. An empty `sep` is a panic that says to use `chars()`, as Python's `split` refuses one |
| `s.contains(part)` | Whether `part` is in `s`; `part` is a `String` or a `Char`: `"aeiou".contains(c)`. An empty `part` is in every text: `"abc".contains("")` is `true` |
| `s.replace(old, new)` | `s` with every `old` replaced. An empty `old` is a panic, as an empty `sep` is for `split` |
| `s.lines()` | The lines, without line endings; `"".lines()` is `[]`, and a line break at the end starts no line: `` `a\nb\n`.lines() `` is `["a", "b"]`, as Python's `splitlines` and Rust's `lines` give |
| `s.chars()` | The characters, as `[Char]` |
| `s.index_of(part)` | The character position of the first `part`, a `String` or a `Char`, or `none`; an empty `part` is found at once, at `0` |
| `s[i]`, `s[#k]` | Character `i`, or `k` from the end, as a `Char` (2.19); counted as `len` counts; out of range panics |
| `s[start:end:step]` | A slice (2.19): characters `start..end`, every `step`th; positions past the end are clamped. `s[:n]` is at most `n` characters, and `s[::-1]` is `s` reversed. There are no `slice` and `truncate` methods |
| `s.trim_start()`, `s.trim_end()` | `s` without the white space at its start, or at its end, as `trim` takes it off both |
| `s.last_index_of(part)` | The character position of the last `part`, a `String` or a `Char`, or `none`; an empty `part` is found at the end, at `s.len()` |
| `s.count(part)` | How many times `part`, a `String` or a `Char`, is in `s`, not counting overlaps: `"banana".count("ana")` is `1`, and `"banana".count('a')` is `3`. An empty `part` is counted between every two characters and at both ends: `s.len() + 1` |
| `s.remove_prefix(p)`, `s.remove_suffix(p)` | `s` without `p` at its start, or at its end; `s` itself when it doesn't start or end with `p`. Both take a `Char` too: `tag.remove_prefix('#')`, `path.remove_suffix('/')` |
| `s.capitalize()` | `s` with its first character in upper case: `"anna".capitalize()` is `"Anna"` |
| `s.title()` | Each word of `s` with its first character in upper case and the rest in lower case: `"the tALE of two".title()` is `"The Tale Of Two"`. Words are as `words()` finds them, and the spaces between them stay as they were |
| `s.words()` | The parts of `s` between runs of spaces, tabs and line breaks: `"  to be	or ".words()` is `["to", "be", "or"]` |
| `s.pad_left(width, fill: ' ')`, `s.pad_right(width, fill: ' ')` | `s` with `fill` (a `Char`) added before it, or after it, until it is `width` characters long: `"7".pad_left(3, '0')` is `"007"`. Text already that long is as it was. `width` is at most 1,000,000 |
| `s.is_blank()` | Whether `s` has only spaces, tabs and line breaks, or nothing |

Lists, in addition to 2.2:

| Method | Gives |
|---|---|
| `items.join(sep)` | For `[String]` and `[Char]`: the items with `sep` between them: `["a", "b"].join("-")` is `"a-b"`. An empty list gives `""` |
| `items.sort()` | A sorted copy, for lists of the types with an order ([1.8](../01-basics/08-operators.md#18-operators)): what `<` compares, a program's own `Comparable` types among them. `[[2, 1], [1, 9]].sort()` is `[[1, 9], [2, 1]]`. `NaN` sorts after every number, here and in `sort_by`, `min` and `max`, so a list holding one still sorts |
| `items.sort_by(key)` | A copy sorted by `key(item)`, which must have an order (1.8); equal keys keep their order. A tuple sorts by several keys: `people.sort_by(p => (p.age, p.name))` |
| `items.find(f)` | The first item where `f` is true, or `none` |
| `items.find_index(f)`, `items.find_last_index(f)` | The position of the first item where `f` is true, or of the last, or `none` |
| `items.for_each(f)` | Calls `f` on every item, in order, for what it does; gives nothing: `names.for_each(n => print(n))` |
| `items.count(f)` | How many items `f` is true for |
| `items.fold(start, f)` | One value made from all the items: `f(so_far, item)` for each item in order, where `so_far` is `start` at first and then what `f` gave last. `[2, 3, 4].fold(1, (product, x) => product * x)` is `24`; an empty list gives `start`. `start` and what `f` gives are of one type. For a plain total write `sum(f)`, which adds floats exactly. An `f` that can fail ends it at its first error (5.2) |
| `items[start:end:step]` | A slice (2.19): items `start..end`, every `step`th, clamped to the list, as for text. `xs[:n]` is the first `n` items, `xs[n:]` all but them, and `xs[::-1]` a reversed copy. There are no `slice`, `take`, `skip` and `reverse` methods (2.19) |
| `items.index_of(x)` | The position of the first `x`, or `none`. It compares with `==`, so `NaN` is never found (1.8): `[math.nan].index_of(math.nan)` is `none` |
| `items.min()`, `items.max()` | The smallest or largest item, by the order of 1.8, or `none` for an empty list: `[[1, 2], [1]].min()` is `[1]`. Of several that are equal, the first |
| `items.pop()` | The last item, which it takes out of the list, or `none` for an empty list. It changes the list, so like `push` it needs a `let` (2.2), and it takes the item out in place when nothing else holds the list: `const top = stack.pop() ?? 0` |
| `items.remove(at)` | The item at position `at`, which it takes out of the list (2.2). Like `pop` it needs a `let` and works in place; a position out of range panics, as `items[at]` does: `const first = queue.remove(0)` |
| `items.remove_many(places)` | The items at several positions, a list or a range, which it takes out of the list, in the order of `places` (2.2): `const two = queue.remove_many(0..2)`. The positions mean the list as it was before the call; one out of range or given twice panics, and nothing is taken |
| `items.insert(at, item)` | Nothing: it puts `item` before position `at`, or at the end when `at` is the length (2.2). Like `push` it needs a `let` and panics on a full list; a position out of range panics: `queue.insert(0, "Anna")` |
| `items.swap(i, j)` | Nothing: it swaps the items at `i` and `j` in place (2.2). It changes the list, so like `push` it needs a `let`; an index out of range panics, as `items[i]` does: `order.swap(0, 2)` |

**What may be left unused** ([decision 0280](../../decisions/0280-list-remove-and-insert.md)). A result must be used (3.7), except where the change is the point and leaving the result can't hide a mistake. These are the built-in methods that change something, give something back and can't fail:

| Method | Its result | May be left unused |
|---|---|---|
| A list's `pop()`, `remove(at)`, `remove_many(places)` | What was taken out | Yes: the list is shorter, as asked |
| `Shared.update(f)` (6.2) | The new value | Yes |
| `tasks.spawn(x)` (9.2) | The task's `Task<T>` | Yes: the task runs in its `Tasks`, as a `spawn` on a line of its own runs |
| `Shared.update_with(f)` (6.2) | What `f` chose to give | No: `update` is the one with nothing to say |
| `send.try_put(v)` (9.4) | Whether `v` was put | No: `false` means it wasn't |
| `receive.take()`, `receive.try_take()` (9.4) | A value, or that there is none | No: a value sent would be lost, and the end of the channel missed |

A dict's and a set's `remove`, a set's `add`, a ring's `push` and a builder's methods give nothing, so there is nothing to leave. A method that gives a new value and changes nothing (`filter`, `sort`, `map`) must always be used, and so must anything that can fail.

A negative count or width counts as 0, as for `List.capacity` (2.2): `"ab".repeat(-1)` is `""`, and `"ab".pad_left(-1)` is `"ab"`. Text that `repeat` would make past 1 GB is a `MemoryError`, a panic when not handled (5.10).

Sets keep insertion order (2.2) and hold each value once:

```kavach
let seen = Set.of("anna", "liam")
seen.add("anna")                  // already there: no change
print(seen.len())                 // 2
```

| Method | Gives |
|---|---|
| `Set.of(a, b, …)` | A set of the values |
| `Set.capacity(n)`, `Set.capacity(n, first)` | A set of at most `n` values, maybe with the values of the list `first` (2.2) |
| `add(x)`, `remove(x)` | Change the set; like `push`, they need a `let` (2.2) |
| `contains`, `len`, `is_empty`, `is_full` | As their names say; `is_full` for a set made by `Set.capacity(n)` holding `n` values (2.2) |
| `to_list()` | The values in insertion order |
| `any(test)`, `all(test)`, `count(test)`, `sum(f)`, `find(test)`, `for_each(f)` | As for a list, over the values in insertion order: `find` gives the first that passes, or `none` |
| `map(f)`, `filter(test)` | A new set: the results, or the values that pass, in insertion order; equal results are kept once |
| `fold(start, f)` | As for a list, over the values in insertion order |
| `a.union(b)` | A new set with the values in either: `a`'s in their order, then those only `b` has, in `b`'s |
| `a.intersection(b)` | A new set with the values in both, in `a`'s order |
| `a.difference(b)` | A new set with the values of `a` that aren't in `b`, in `a`'s order |

`a` and `b` stay as they were, and a new set has no limit, even when `a` was made by `Set.capacity(n)`, as `filter` gives a list with none.

A `for` loop over a set visits its values in insertion order.

```kavach
const sizes = Set.of("pear", "fig", "apple")
print(sizes.all(w => w.len() >= 3))       // true
print(sizes.sum(w => w.len()))            // 12
print(sizes.map(w => w.len() % 2))        // Set.of(0, 1): equal results kept once
print(sizes.filter(w => w.contains("p"))) // Set.of("pear", "apple")

const red = Set.of("apple", "cherry")
print(sizes.union(red))                   // Set.of("pear", "fig", "apple", "cherry")
print(sizes.intersection(red))            // Set.of("apple")
print(sizes.difference(red))              // Set.of("pear", "fig")
```

Each job has one method. Names other languages use for the same job are compile errors that name Kavach's: `some` names `any(test)`, `every` names `all(test)`, `includes` names `contains(x)`, a dict's `contains`, `has` and `has_key` name `contains_key(key)`, `each` and `forEach` name `for_each(f)`, `reduce` names `fold(start, f)`, and a dict's `update` names `a = a.merge(b)`. Method names are `snake_case`, as all names of values are (1.5): `findIndex` and `indexOf` name `find_index(test)` and `index_of(x)`. `find_index` finds the first match, as `index_of` finds the first `x`, so `find_first_index` names `find_index(test)` too.

A ring (`Ring<T>`, 2.2) has `push`, `len`, `is_empty`, `is_full`, `first`, `last`, `get`, `contains` and `to_list`, oldest item first; a push onto a full ring drops the oldest.

### Grouping and statistics

A list of records works like a table. It can be grouped, counted and summed per key, summarized, and joined with another list on a key, as pandas, polars and R's dplyr do ([decision 0135](../../decisions/0135-tables-and-grouping.md)). Every key and every column is a lambda, so the compiler checks it: a misspelled field is a compile error, not a wrong answer. `std.table` (14.34) has the same methods for big data kept in columns.

```kavach
type Sale {
    region: String
    month: Int
    amount: Float
}

const sales = [
    Sale(region: "north", month: 1, amount: 120.0),
    Sale(region: "south", month: 1, amount: 80.0),
    Sale(region: "north", month: 2, amount: 100.0),
]

print(sales.count_by(.region))                                   // {"north": 2, "south": 1}
print(sales.group_by(.region).map_values(g => g.sum(.amount)))  // {"north": 220.0, "south": 80.0}
print(sales.mean(.amount) ?? 0.0)                                // 100.0
print(sales.max_by(.amount)?.month ?? 0)                         // 1
print(sales.map(s => (region: s.region, amount: s.amount)))      // two columns picked out
```

Lists:

| Method | Gives |
|---|---|
| `items.group_by(key) -> {K: [T]}` | The items for each `key(item)`: keys in the order first seen, items in their order. `sales.group_by(.region)` |
| `items.count_by(key) -> {K: Int}` | How many items have each key, in the order first seen: `words.count_by(w => w)` |
| `items.unique() -> [T]` | Each item once, in the order first seen: `[3, 1, 3].unique()` is `[3, 1]` |
| `items.unique_by(key) -> [T]` | The first item with each key, in order: `sales.unique_by(.region)` is one sale for each region |
| `items.min_by(f) -> T?`, `items.max_by(f) -> T?` | The item whose `f(item)` is smallest, or largest; the first one on a tie, and `none` for an empty list: `sales.min_by(.amount)` |
| `items.mean(f) -> Float?` | The average of `f(item)`, or `none` for an empty list: `sales.mean(.amount)` |
| `items.median(f) -> Float?` | The middle `f(item)` in sorted order; halfway between the two middle ones for an even count; `none` for an empty list |
| `items.var(f, correction: 1) -> Float?`, `items.std(f, correction: 1) -> Float?` | The variance of `f(item)`, divided by the count minus `correction`, and its square root, the standard deviation. The default, 1, gives the sample form, as pandas and R do; `correction: 0` gives the population form, as NumPy does. `none` when the count is not above `correction` |
| `items.describe(f) -> Summary?` | A summary of `f(item)`: `count`, `mean`, `std`, `min`, `q1`, `median`, `q3`, `max`; `none` for an empty list |
| `items.inner_join(other, key, other_key, row) -> [S]` | `row(a, b)` for each item `a` and item `b` of `other` with `key(a) == other_key(b)` |
| `items.left_join(other, key, other_key, row) -> [S]` | The same, and `row(a, none)` for each item `a` that matches nothing; `row` takes a `U?` |
| `items.pivot(row_key, column_key, cell) -> {R: {C: V}}` | For each `row_key(item)`, and in it each `column_key(item)`, `cell` of the list of items with both keys |

Dicts:

| Method | Gives |
|---|---|
| `d.map_values(f) -> {K: U}` | The same keys, in their order, each value through `f`: `{"a": [1, 2]}.map_values(g => g.len())` is `{"a": 2}` |
| `a.merge(b) -> {K: V}` | A new dict with the keys of both, and `b`'s value where both have one: `a`'s keys in their order, then those only `b` has, in `b`'s. `defaults.merge(given)`. `a` and `b` stay as they were, and the new dict has no limit |
| `d.to_list() -> [(K, V)]` | The keys and values as pairs, in insertion order, so the list's methods apply: `counts.to_list().sort_by(p => -p.1)` |

**Keys.** A key is any value, compared as a dict compares its keys (2.2): `0.0` and `-0.0` are one key, and NaN is one key. A tuple groups by several keys at once: `sales.group_by(s => (s.region, s.month))`.

**Numbers.** `mean`, `median`, `var`, `std` and `describe` take a lambda that gives any number type (`Number`, 2.9), as `sum` does. Sums and means are exact, so they give the same bits in any order: on one core, on all cores and on the GPU (15.5):

- `mean` and `median` give a `Float` for whole numbers and `Float`, a `Float32` for `Float32`, and a `Decimal` for `Decimal`, a plain one for a `Decimal<digits: d, places: p>` too (2.1). A `Decimal` mean that doesn't end keeps 18 digits after the point, as a `Decimal` division does (2.1). `var`, `std` and `describe` give `Float`s for every number type, and `std` is the square root of `var`, rounded as `math.sqrt` rounds a `Float` (14.5).
- `sum(f)` of whole numbers with limits of their own, a range or a size smaller than `Int` (`Int<range: 0..=100>`, `UInt<bits: 12>`, `Int8`), is a plain `Int`: the limits are about each number, not about a total ([decision 0268](../../decisions/0268-written-numbers-and-typed-variables.md)). So a total past them is no panic, and an empty list's is 0 even where 0 is out of the range. This holds for a list, a set, a stream, a table (14.34), a sum per key and a pivot, on the CPU and on the GPU. To keep the total in the limits, convert it: `Int<range: 0..=100>(marks.sum(m => m))`. A `UInt64` or a wider type keeps its own type, as an `Int` may not hold its total; so does a `T` in generic code (2.9), whose sum is checked against `T`'s limits. `min(f)`, `max(f)` and the like give one of the numbers, so they keep its type, and `mean` and `median` are `Float`s, which have no limits. A `Decimal<digits: d, places: p>`'s sum keeps its type (2.1).

```kavach
const marks: [Int<range: 0..=100>] = [80, 70, 95]
print(marks.sum(m => m))                 // 245, an `Int`
print(marks.max())                       // 95, an `Int<range: 0..=100>?`
```
- `sum(f)` of floats (`Float` or `Float32`) is the exact sum of the values, rounded once to the lambda's type, to the nearest, a tie to the even one ([decision 0135](../../decisions/0135-tables-and-grouping.md)). So `[1e20, 1.0, -1e20].sum(x => x)` is `1.0`, where adding in order gives `0.0`, and `[0.1, 0.2, 0.3].sum(x => x)` is `0.6`, where adding in order gives `0.6000000000000001`. A `Float32` sum is rounded once, to a `Float32`, never to a `Float` on the way. A NaN, or infinities of both signs, give NaN; an infinity gives that infinity; an exact sum that rounds past the type's largest value gives an infinity. A sum of zeros is `-0.0` only when every value is `-0.0`, as IEEE 754 says, and an empty sum is `0.0`. A set's and a table's `sum(f)` are the same. A `+` or `+=` written in the code still adds in its order (2.1).
- `sum(f)` runs on one core, as a loop does (4.9). Written `on cores xs.sum(f)` (or `on cores(n)`, at most `n`), a list's sum is spread over the cores: each core adds its part of the items into an exact sum of its own, and the parts are merged exactly at the end, so the result has the same bits as on one core. A whole-number sum is spread too, and panics only where the sum on one core does, at the same item. A lambda is spread when it does only arithmetic on the item or on the number fields of a record item (`o => o.price * rate`), numbers written in the code, numbers from outside (whole or float) and items of lists; any other runs on one core and gives the same value.

```kavach
const total = on cores prices.sum(p => p * 1.2)    // all cores; the same bits as `prices.sum(p => p * 1.2)`
```
- `mean` adds exactly too, with no overflow, and divides the exact sum by the count, rounding once: the result is the float nearest the true mean, for whole numbers and floats. A `Decimal` mean is exact; one that doesn't end keeps 18 digits after the point and leaves out the rest, as a `Decimal` division does (2.1).
- `std` is the square root of `var`, rounded once as a `Float`'s square root is.
- `var` works out the mean first. Each squared difference from it is a float, and they are added exactly, as `sum` adds.
- `median` and `describe` sort as `sort` does: NaN after every number. A NaN makes `mean`, `var` and `std` NaN, as IEEE 754 does. Nothing is skipped without saying: to leave values out, `filter` them first.
- The quartiles `q1` and `q3`, and the median, are at 0.25, 0.5 and 0.75 of the way through the sorted values: the value at position `p × (count − 1)`, or the point that far between its two neighbors, as pandas, NumPy and R do by default.

`describe` gives an anonymous record (2.14), called `Summary` on this page. `std` is `none` for a single value:

```kavach
type Summary = (count: Int, mean: Float, std: Float?, min: Float, q1: Float, median: Float, q3: Float, max: Float)

const s = [2.0, 4.0, 4.0, 5.0].describe(x => x)
print(s?.median ?? 0.0)          // 4.0
print(s?.q1 ?? 0.0)              // 3.5: position 0.75, three quarters of the way from 2.0 to 4.0
```

**Joins.** `inner_join` and `left_join` give the joined rows in the order of `items`; an item's matches come in the order of `other`. Two items of `other` with one key give two rows, as SQL does. A join builds a dict of `other` by its key, so its time grows with the two lengths and the result, not their product. The keys are of one type. A right join is a left join written the other way round: `users.left_join(orders, .id, .user_id, row)`.

```kavach
type User {
    id: Int
    name: String
}

type Order {
    user_id: Int
    total: Float
}

const named = orders.inner_join(users, .user_id, .id, (o, u) => (name: u.name, total: o.total))
const listed = orders.left_join(users, .user_id, .id, (o, u) => (name: u?.name ?? "unknown", total: o.total))
```

**Pivots.** `pivot` means `group_by(row_key).map_values(g => g.group_by(column_key).map_values(cell))`. Each row's dict holds only the cells that have items, so a missing cell is read with `??`:

```kavach
const by_month = sales.pivot(.region, .month, g => g.sum(.amount))
print((by_month["north"] ?? {:})[2] ?? 0.0)     // 100.0
print((by_month["south"] ?? {:})[2] ?? 0.0)     // 0.0: no sale there
```

**One name for each job.** Picking columns out is `map` to an anonymous record (2.14), as the first example does; there is no `select`. A sum per key is `group_by(key).map_values(g => g.sum(f))`. Names other tools use are compile errors that name Kavach's: `sum_by` names that form and `sum(f)`, `value_counts` names `count_by`, `distinct` and `drop_duplicates` name `unique` and `unique_by`, a list's `merge` and a `join` given lambdas name `inner_join`, `select` names `map`, and `average` and `avg` name `mean`. A range has them too, as it has every method that reads a list (2.2).

**A sum per key is one pass.** On a list or a table (14.34), `items.group_by(key).map_values(g => g.sum(f))` makes no groups: it goes through the items once, in order, works out `key(item)` and `f(item)` for each, and keeps a running sum for each key, as pandas' `groupby().sum()` does. The result is the same dict: the keys in the order first seen, each sum as `sum` gives it. Floats are added exactly and rounded once; whole numbers are checked, so a running sum that leaves its type panics, as `sum` does. This holds when the lambda is `g => g.sum(f)` and `f` doesn't use `g`; any other lambda gets the groups.

```kavach
const per_region = sales.group_by(.region).map_values(g => g.sum(.amount))   // one pass, no groups
```

These replace `collections.unique(items)` and `collections.counts(items)` (14.9), now `items.unique()` and `items.count_by(x => x)`, and `math.mean(xs)` (14.5), now `xs.mean(x => x)`.

### Characters

A `Char` says what kind of character it is:

| Method | Gives `true` when the character is |
|---|---|
| `c.is_digit()` | `0` to `9`: the digits `Int(text)` reads |
| `c.is_letter()` | a letter in any script: `'a'`, `'Ж'`, `'日'` |
| `c.is_alphanumeric()` | a letter or a digit, as above |
| `c.is_whitespace()` | white space: a space, a tab, a line break, and Unicode's other spaces |
| `c.is_upper()`, `c.is_lower()` | an upper-case or a lower-case letter; a character with no case is neither |

```kavach
const id = "user_42"
print(id.chars().all(c => c.is_alphanumeric() or c == '_'))    // true
print('7'.is_digit())                                          // true
print('٣'.is_digit())                                          // false: Arabic-Indic three
print('é'.is_letter())                                         // true
```

Letters, white space and case are Unicode's (its `Alphabetic`, `White_Space`, `Uppercase` and `Lowercase` properties). Digits are only `0` to `9`, so a character `is_digit()` accepts is one a number can be read from. To change a character's case, change the text's: `c.upper()` isn't a method, as one character can become two (`'ß'` is `"SS"`); write `` `{c}`.upper() ``.
