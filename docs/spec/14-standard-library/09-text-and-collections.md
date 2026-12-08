# 14.9 std.text and std.collections

Written in Kavach, with contracts and examples like any other code.

| Function | Gives |
|---|---|
| `text.find_ints(s)` | Every whole number written inside `s`, in order: `"a12b34"` gives `[12, 34]` |
| `text.find_int(s)` | The first of them, or `none`: `"sd23"` gives `23` |
| `text.find_float(s)` | The first number with its fraction, or `none`: `"pi is 3.14!"` gives `3.14`. A whole number counts too: `"3 kg"` gives `3.0` |
| `text.nfc(s)`, `text.nfd(s)`, `text.nfkc(s)`, `text.nfkd(s)` | `s` in a Unicode normal form (UAX #15), so texts written with different code points compare equal: `nfc` joins a letter and its accent into one code point, `nfd` splits them, and the `k` forms also turn compatibility characters into plain ones (`ﬁ` into `fi`, full-width `１` into `1`). The runtime gives these four ([decision 0102](../../decisions/0102-unicode-normalization.md)); the rest of `std.text` is written in Kavach |
| `collections.chunks(items, size)` | The items in lists of `size` (the last may be shorter). It has `require size > 0`: a size of 0 or below panics, and one known while compiling is a compile error (7.7): `collections.chunks(ids, 0)` |
| `collections.zip(a, b)` | Pairs of items at the same position, as long as the shorter list |
| `collections.flatten(lists)` | The items of all the lists, in order |
| `Part`, `part.bounds(len)` | A slice as written, which a type's own `slice` method is given, and its plain numbers for `len` items (2.16) |

Each item once, and how many times each item appears, are list methods (14.2): `items.unique()` and `items.count_by(x => x)`. `collections.unique` and `collections.counts` are compile errors that name them ([decision 0135](../../decisions/0135-tables-and-grouping.md)).

**Finding numbers in text.** `Int(s)` reads the whole text strictly and fails on anything else (2.1). The `find_` functions look for numbers *inside* other text instead, by these rules, so the result never depends on guesswork:

- A number is a run of the digits `0` to `9`. `find_float` also takes one `.` followed by more digits.
- A `-` just before the digits is its sign, unless that `-` follows a letter or digit: `"-5 °C"` is `-5`, but `"item-3"` is `3` and `"10-20"` is `10` and `20`.
- A comma or any other mark ends a number: `"₹1,299"` gives `1` and `299`. Digit groups are never joined, since `,` means a thousands separator in one place and a decimal point in another.
- A whole number too big for `Int` is left out.

```kavach
use std.text

const total = text.find_int("Total: 42 items") ?? 0    // 42
const all = text.find_ints("rooms 12, 14 and 15")       // [12, 14, 15]
```

