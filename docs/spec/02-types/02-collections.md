# 2.2 Collections

Type | Shorthand | Literal |
|---|---|---|
| `List<T>` | `[T]` | `[1, 2, 3]` |
| `Dict<K, V>` | `{K: V}` | `{"anna": 31, "liam": 27}`, empty: `{:}` |
| `Set<T>` | – | `Set.of(1, 2, 3)` |

```kavach
const names = ["Anna", "Liam"]
const first = names[0]           // panics if out of range
const last = names[#1]           // "Liam": `#1` is the last item (2.19)
const maybe = names.get(5)       // returns String? (none if out of range, or below 0)
const rest = names[1:]           // ["Liam"]: a slice (2.19)

const ages = {"anna": 31}
const age = ages["anna"]         // returns Int? (dicts always return optionals)

const user = {name: "Anna", city: "Rome"}    // keys written as names are text: "name", "city"
const key = "role"
const roles = {[key]: "admin"}               // a key in brackets is the value of what is inside
```

**Dicts** are written with braces ([decision 0129](../../decisions/0129-maps-written-with-braces.md), [decision 0130](../../decisions/0130-map-renamed-dict.md)): a value `{key: value, …}`, an empty one `{:}`, and the type `{K: V}` (`Dict<K, V>`); `[K: V]` is a compile error that says to write braces. A key written as a plain name is that text; a key in brackets, `{[key]: 1}`, is the value of what is inside; other keys are literals (`{"first name": 1}`, `{1: "one"}`) or tuples (`{(x, 1): "a"}`). A key worked out by code, such as `{k(): 1}` or `{"b" + "c": 2}`, goes in brackets, `{[k()]: 1}`: without them the braces read as a block, and the compile error says to add them. `["a": 1]` and `[:]` are compile errors that say to write braces. `{` after `if`, `fn`, `for`, `=>` and the like still starts a block, and `{}` is an empty block.

**Limits in the type** ([decision 0137](../../decisions/0137-numbers-in-types.md), 2.9). A list, dict, set or ring may say in its type how many entries it holds **at most**, with `max`. A list may instead say how many it holds **exactly**, with `len`. The number goes in `<…>` right after the collection's type, in either spelling:

| Written | Holds |
|---|---|
| `[Int]<max: 2>`, `List<Int, max: 2>` | At most 2 items |
| `[Float]<len: 3>`, `List<Float, len: 3>` | Exactly 3 items |
| `{String: Int}<max: 100>`, `Dict<String, Int, max: 100>` | At most 100 keys |
| `Set<Int, max: 10>` | At most 10 values |
| `Ring<Float, max: 100>` | The last 100 items pushed (below) |

`<…>` belongs to the type just before it: `{String: [Int]<max: 5>}` is a dict of lists of at most 5 items each, with no limit on its keys, and `{String: Int<bits: 8>}` is a dict of 8-bit numbers (2.1). `[Int, max: 2]` and `[Float, len: 3]` are compile errors that show `[Int]<max: 2>` and `[Float]<len: 3>`: they read as lists of two items.

```kavach
let recent: [Float]<max: 3> = [0.5]        // 0.5, and room for 2 more
recent.push(1.5)
recent.push(2.5)
print(recent.is_full())                     // true
recent.push(3.5)                            // error: this always panics: the list is full (max 3)

let ages: {String: Int}<max: 2> = {"anna": 31}
ages["anna"] = 32                           // changes a key: not adding, so no panic
ages["liam"] = 27                           // now full
let seen: Set<Int, max: 2> = Set.of(7, 7)   // one entry: 7
let a: List<max: 2> = []                    // the item type comes from the push below
a.push(1)
const three: [Int]<max: 2> = [1, 2, 3]      // compile error: 3 items, and the type holds 2
```

- Room for all the entries is made at once, so filling never stops to make room. A limit past 1,048,576 makes room for that many, and then as it fills: a limit says how many entries may go in, not that the machine has the memory for them, and running out of it is a panic (2.25) (for a maintainer's review). Adding an entry to a full one is a panic; `is_full()` says whether it is full, so a program can check first.
- A literal with more entries than the limit is a compile error. Set values or dict keys known while compiling that are equal count once, as `Set.of(7, 7)` above. Values worked out while running count one each, even when they turn out equal, so they may not fit: `Set.of(a, a)` for a parameter `a` is a compile error against `max: 1` (a maintainer, 2026-12-08).
- The item types may be left out and are inferred, as for `let a = []`: `List<max: 2>`, `Dict<max: 100>`, `Set<max: 10>`.
- A limit is from 0 to 4,294,967,294 (2³² − 2); another is a compile error (`literal`, 13.6).

**A list of fixed length**, `[Float]<len: 3>`, holds exactly 3 items, always. An item may be set in place, and two items swapped (`swap`, below); `push`, `insert`, `pop`, `remove`, `remove_many` and `+=` are compile errors. An index written as a number is checked while compiling.

```kavach
let v: [Float]<len: 3> = [1.0, 2.0, 3.0]
v[0] = 0.5
v.push(4.0)              // compile error: a `[Float]<len: 3>` always holds 3 items
print(v[3])              // compile error: index 3 is past `List<Float, len: 3>`
```

`List<T, len: n>.filled(v)` makes a list of fixed length: exactly `n` items, each `v`. It never fails, so it needs no `try`, and `n` may be a number parameter (2.9). It is written with `List<…>`: `[T]` in code is a list literal.

A list of fixed length given where a plain list is expected is a plain list there: its length doesn't go with it while running, so the code that takes it may change how many items it holds. A `max` limit goes with the value (below).

```kavach
fn zeros<n: Int>() -> [Float]<len: n> {
    List<Float, len: n>.filled(0.0)
}

fn grow(xs: [Float]) -> [Float] {
    let more = xs
    more.push(9.0)           // a plain list here
    more
}

const z: [Float]<len: 3> = zeros()     // [0.0, 0.0, 0.0]
print(grow(z).len())                   // 4
```

**Making a plain collection limited.** Only `try` (or `catch`) does it. The type with its limit, called with the collection, fails with a `SizeError` when it has too many entries (for `len`, not exactly that many), as `try Int(text)` fails (2.1). Without `try` or `catch` it is a compile error, unless the collection is a literal. The other way needs nothing: a limited collection may be given where a plain one is expected, and it keeps its limit, as one made by `capacity` does (below).

```kavach
fn pair(xs: [Int]) -> [Int]<max: 2> ! SizeError {
    try List<Int, max: 2>(xs)        // fails when xs has more than 2 items
}
```

**A limit known only while running.** `List.capacity(n)`, `Dict.capacity(n)`, `Set.capacity(n)` and `Ring.capacity(n)` make an empty collection of at most `n` entries, for an `n` worked out while the program runs. Its type is the plain one (`[T]`), and the limit belongs to the value. A number known while compiling is a compile error (`literal`, 13.6) that names the type to write: `List.capacity(5)` says `List<max: 5>`. A number below 0 counts as 0; one above 4,294,967,294 is a panic. A second argument gives the first entries: a list for `List`, `Set` and `Ring`, a dict for `Dict`. More first entries than `n` is a panic, except for a ring (below).

```kavach
fn window(n: Int) -> [Float] {
    List.capacity(n, [0.5])                  // 0.5, and room for n - 1 more
}

let r: [Int] = List.capacity(5)              // compile error: the limit is known: write `List<max: 5>`
```

The items can be of any type, collections with a limit too: each inner collection keeps its own limit. Items of different kinds go in one collection through a union ([2.6](06-unions.md)):

```kavach
type Reading = Heat(celsius: Float) | Note(text: String)

let log: [Reading]<max: 100> = []
log.push(Reading.Heat(celsius: 21.5))
log.push(Reading.Note(text: "door opened"))

let groups: {String: [Int]<max: 3>}<max: 10> = {:}
groups["small"] = [1, 2]                     // a dict of at most 10 lists, each of at most 3
```

A limit goes with the collection: a copy has it too (`let b = a`), and so does the collection after `push`, `insert`, `+=`, `add`, `remove`, `remove_many`, `pop` or an item set in place. A new collection made from it (`xs + ys`, `sort()`, `map`, `filter`, `keys()`, …) has no limit, and its type is the plain one. Tuples need none: their size is fixed by their type (2.3).

Dicts and sets keep **insertion order**: iterating visits items in the order they were first added, so output and tests are always repeatable.

- A dict literal that writes a key twice keeps the last value, in the place of the first: `{"a": 1, "b": 2, "a": 3}` is `{"a": 3, "b": 2}`.
- `keys()` and `values()` give lists, in that order: `ages.keys()` is a `[String]`.
- `is_full()` on a list, dict or set with no limit is `false`.
- `ages.remove(name)` with a key that isn't there, or a set's `remove` of a value it doesn't hold, changes nothing: no error, no panic.
- `ages.contains_key(name)` is whether the key is there, also when its value is `none`. `ages.get(name)` is `none` both when the key is missing and when its value is `none`; `contains_key` tells them apart, and looks up the one key, as `get` does:

```kavach
const ages = {"anna": 31, "liam": none}  // {String: Int?}
print(ages.contains_key("liam"))         // true: there, with the value none
print(ages.contains_key("maria"))        // false
```

Methods of lists: `len`, `is_empty`, `is_full`, `get`, `first`, `last`, `contains`, `enumerate`, `push`, `insert`, `pop`, `remove`, `remove_many`, `swap`, and `filter`, `map`, `flat_map`, `any`, `all`, `sum` with a lambda (an empty list's `sum` is the zero of the lambda's result: `0`, or `0.0` for a `Float`). Methods of dicts: `len`, `is_empty`, `is_full`, `get`, `contains_key`, `keys`, `values`, `remove`. Sets have `any`, `all`, `count`, `sum`, `fold`, `find`, `for_each`, `map` and `filter` too, over their values in insertion order. More methods, and sets', are in [14.2](../14-standard-library/02-built-in-methods.md#142-methods-of-built-in-types).

There is one way to set an item: `items[i] = v` changes an item of a list, and `ages[name] = v` adds or changes a key. `push` and `remove` change the collection they are called on, so like assignment they need a `let`:

```kavach
let ages = {"anna": 31}
ages["liam"] = 27              // adds "liam"
ages.remove("anna")            // ages is now {"liam": 27}

const fixed = [1, 2]
fixed.push(3)                  // error: `fixed` is a `const`: declare it with `let`
```

Called on a value that no variable holds, such as the list a function gives (`numbers().push(3)`) or a slice (`xs[0:2].push(3)`, 2.19), the change would be lost, so that is a compile error too, and so is setting a part of one (`numbers()[0] = 3`).

A changing method (`push`, `insert`, `pop`, `remove`, `remove_many`, `swap`, `add`) also works on an item or a dict entry, and changes it where it is, so `rows[i].push(x)` and `groups["small"].push(x)` change the list inside. On a dict entry it means what `groups["small"] += [x]` means, and a missing key panics, naming it, as an index out of range does for a list. Any other use of `groups["small"]` reads it, and a read is an optional (`none` when the key is missing), so a method that only reads goes through `?.` or `??`:

```kavach
let groups = {"small": [1, 2]}
groups["small"].push(3)                  // {"small": [1, 2, 3]}
groups["large"].push(9)                  // panic: the dict has no key `large`
print(groups["small"]?.len())            // 3
print((groups["large"] ?? []).len())     // 0
```

**Swapping two items.** `xs.swap(i, j)` swaps the items at positions `i` and `j`, in place, and gives nothing. It changes the list, so like `push` it needs a `let`: on a `const` or a frozen value (2.20) it is a compile error. It works on an item or a dict entry too, as above: `rows[k].swap(0, 1)`. An index out of range panics with the message `xs[i]` gives, and the list doesn't change. `xs.swap(i, i)` changes nothing. When nothing else holds the list, the two items change places where they are, with nothing copied (6.1), text and records included.

```kavach
let xs = ["a", "b", "c"]
xs.swap(0, 2)                  // ["c", "b", "a"]
xs.swap(1, 1)                  // no change
xs.swap(0, 3)                  // error: this always panics: index 3 is out of range: the list has 3 items
```

**Taking items out, and putting one in** ([decision 0280](../../decisions/0280-list-remove-and-insert.md)). These work by position, never by value, and change the list, so like `push` they need a `let`:

| Method | What it does |
|---|---|
| `xs.remove(at) -> T` | Takes out the item at position `at` and gives it back. The items after it move down by one |
| `xs.remove_many(places) -> [T]` | Takes out the items at several positions, a list (`[1, 3]`) or a range (`0..2`, `1..=3`), and gives them back as a list, in the order of `places` |
| `xs.insert(at, item)` | Puts `item` before position `at`. The items from there on move up by one. With `at` equal to the length, it adds `item` at the end |

```kavach
let queue = ["Anna", "Liam", "Maria"]
const first = queue.remove(0)          // "Anna"; queue is now ["Liam", "Maria"]
queue.insert(1, "Noah")                // ["Liam", "Noah", "Maria"]
queue.insert(3, "Emma")                // ["Liam", "Noah", "Maria", "Emma"]
const out = queue.remove_many([2, 0])  // ["Maria", "Liam"]; queue is now ["Noah", "Emma"]
const late = queue.remove(5)           // compile error: index 5 is out of range: the list has 2 items
```

- **A position out of range panics** with the message `xs[i]` gives, and the list doesn't change. So does one below 0: positions count from the start (2.19), and `#k` is written only in brackets. The last item is `xs.pop()`.
- What `remove` and `remove_many` give back may be left unused, as what `pop` gives may (3.7): `xs.remove(at)` alone on a line deletes the item.
- **All the positions of `remove_many` mean the list as it was before the call**, so nothing shifts in between. On `["a", "b", "c", "d", "e"]`, `remove_many([1, 3])` takes `"b"` and `"d"`, while `remove(1)` and then `remove(3)` take `"b"` and `"e"`.
- **`remove_many` is all or nothing.** Every position is checked first: one out of range, or the same one twice, panics and leaves the list as it was. An empty list or range takes nothing and gives `[]`.
- A position that is certain to be wrong, from known values (1.8), is a compile error (`always-fails`, 7.7).
- `insert` into a full list (`max`, above) panics as `push` does. What `remove_many` gives is a new list, with no limit.
- They work on an item, a field or a dict entry too, as above: `rows[k].remove(0)`. When nothing else holds the list, the items move where they are, with nothing copied (6.1); a copy made before doesn't change. `remove` and `insert` take time that grows with the items after `at`; `remove_many` goes over the list once, however many it takes.
- In a `for` over the same list, they are allowed as `push` is: the loop walks the list as it was when it began (4.4).
- `xs.remove(1, 3)` is a compile error that names both things it may mean: `remove_many([1, 3])`, two items, and `remove_many(1..4)`, three items from 1. To take out an item by its value, find its position first, or keep the others: `names.filter(n => n != "Liam")`.

```kavach
let names = ["Anna", "Liam", "Maria"]
if let at = names.index_of("Liam") {
    names.remove(at)                   // names is now ["Anna", "Maria"]
}
```

Tuple assignment (1.14) swaps any two places, items of two lists or fields too: `(xs[i], ys[j]) = (ys[j], xs[i])`.

`xs + ys` is a new list: the items of `xs`, then those of `ys`. Both are lists of the same type, and neither changes. `xs += ys` adds the items of `ys` to the end of `xs`, so like `push` it needs a `let`; when nothing else holds `xs`, it grows in place (6.1), without copying what it holds:

```kavach
const evens = [2, 4]
const all = evens + [6, 8]     // [2, 4, 6, 8]; evens is still [2, 4]
let log = ["start"]
log += ["step 1", "step 2"]    // log is now ["start", "step 1", "step 2"]
```

A range (`a..b`, `a..=b`, 1.8) has the methods of a list that read it, as the list of its numbers in order would give them: `(1..=3).map(i => i * i)` is `[1, 4, 9]`, and `(0..n).sum(i => i)` adds `0` to `n - 1`. `to_list()` gives that list. Methods that change a list (`push`, `pop`, `remove`) are not a range's. A range that never ends (`0..infinity`) has none of them: only a `for` counts it (1.8).

```kavach
const squares = (1..=4).map(i => i * i)         // [1, 4, 9, 16]
const evens = (0..10).filter(i => i % 2 == 0)   // [0, 2, 4, 6, 8]
const total = (1..=100).sum(i => i)             // 5050
const has = (0..10).contains(10)                // false: 10 is past the end
const digits = (0..10).to_list()                // [0, 1, …, 9]
```

A range is a value: a variable, a list or a lambda's parameter can hold it, and a `for` and the methods above read it as they read `a..b` written in place. It prints as its start and its end left out, so `0..=4` prints `0..5`. When the end left out would not fit the range's type, it prints its last value with `..=` instead: a `UInt8` range `250..=255` prints `250..=255`. Two ranges are equal when their starts are equal and their ends, counted as left out, are equal: `0..=4 == 0..5` is `true`.

```kavach
const r = 1..=3
print(r)                     // 1..4
print(r.sum(i => i))         // 6
const parts = [0..2, 5..7]
print(parts.map(p => p.len()))  // [2, 2]
print(parts[0] == 0..=1)     // true
```

**A range's type** is written `Range<T>`, where `T` is the whole-number type it counts: `Range<Int>`, `Range<UInt8>`, `Range<Int<bits: 128>>` (a maintainer, 2026-12-06). It is the name messages show. So a parameter, a result, a record's field, a list's item or a dict's value can be a range, and `0..n` or `0..=n` goes in as written. A range counts whole numbers only (1.8), so `Range<Float>` is a compile error, and a range that never ends (`0..infinity`) can't be given to one, as only a `for` counts it. It prints and compares as above, and has the list methods that read it. `contains`, `index_of`, `get`, `len`, `is_empty`, `first`, `last`, `min` and `max` of any range are worked out from its ends, so `(1..=12).contains(month)` is two comparisons. A `for` over it, and a list method with a function, such as `r.sum(i => i)`, count, as over a range written there, and make no list, so its length costs no memory. In JSON it is written as its printed form, `"0..5"`, one way only, as a function is (2.12): `json.decode` of a type that holds a range is a compile error.

```kavach
type Section {
    name: String
    span: Range<Int>
}

fn total(r: Range<Int>) -> Int {
    r.sum(i => i)
}

const w = Section(name: "w", span: 2..5)
print(total(w.span))          // 9
print(json.stringify(w))      // {"name":"w","span":"2..5"}
const bytes: Range<UInt8> = 250..=255
fn bad(r: Range<Float>) { }   // error: a range counts whole numbers
```

**Rings.** `Ring<T, max: n>` keeps the last `n` items pushed. `Ring<T, max: n>()`, or `Ring()` where the variable's type says it, makes an empty one; when it is full, `push` drops the oldest item to make room, where a full list would panic. The items are in the order they were pushed, oldest first: `first()` is the oldest, `last()` the newest, `get(0)` the oldest, and `for` visits them in that order. A list given, as in `Ring<T, max: n>(items)` or `Ring.capacity(n, items)`, makes the first items; given more than `n`, the ring keeps the last `n`, so making a ring never fails. `Ring.capacity(n)` makes a `Ring<T>` whose size is known only while running, as for a list.

```kavach
let recent: Ring<Float, max: 3> = Ring()
for t in [1.0, 2.0, 3.0, 4.0] {
    recent.push(t)             // the fourth push drops 1.0
}
print(recent)                  // [2.0, 3.0, 4.0]
print(recent.first() ?? 0.0)   // 2.0
const kept = Ring<String, max: 2>(["a", "b", "c"])   // "b", "c"
```

A ring has the methods `push`, `len`, `is_empty`, `is_full`, `first`, `last`, `get`, `contains` and `to_list()`, which gives a list of its items, oldest first, with no limit. A ring prints as that list. A ring is a type of its own, not a list: a function that takes a `[T]` is never given a ring, so pushing onto a list never drops an item without saying so. Like a list's limit, a ring's size goes with its copies.

**What can be a key.** Any value can be a dict's key or a set's item: numbers, text, tuples, records, unions, and lists, dicts and sets too. Kavach's values never change in place (6.1), so a key can't change while it is in a dict. Keys are compared by value, as `==` compares (1.8), with two rules for floats, so every float has one place:

- `0.0` and `-0.0` are one key.
- NaN is one key: NaN equals NaN as a key or a set item, though `==` keeps NaN equal to nothing, as IEEE 754 has it.

```kavach
let zero = 0.0
const nan = zero / zero
const seen: {Float: String} = {[nan]: "not a number", 0.0: "zero"}
print(seen[nan] ?? "missing")        // not a number
print(seen[-0.0] ?? "missing")       // zero
print(Set.of(nan, nan, 0.0, -0.0).len())   // 2
const grid: {(Int, Int): String} = {(0, 0): "start"}
```

**`if` and `for` inside a list literal** ([decision 0201](../../decisions/0201-if-and-for-in-list-literals.md)). An item of a list literal may be an `if` or a `for`. An `if` gives its branch's item, or no item when its condition is false and it has no `else`. A `for` gives one item each round. They mix with plain items, and the items come in the order written:

```kavach
fn menu(signed_in: Bool, pages: [String]) -> [String] {
    ["Home", if signed_in { "Profile" }, for p in pages { p + "!" }, "Help"]
}

print(menu(true, ["a", "b"]))    // ["Home", "Profile", "a!", "b!", "Help"]
print(menu(false, []))           // ["Home", "Help"]
```

- The body of each is a block, as anywhere (1.4): its lines run in order, and its last line is the item. A `const` made there is the body's own.
- That last line may be an `if` or a `for` again, which gives its items in its place: `[for row in rows { for n in row { n } }]` gives every number of every row.
- `if let` (2.7), `else` and `else if` work as in a plain `if`: `[if let name = user { name } else { "guest" }]`.
- Every item has the list's item type, worked out from all the items as for a plain literal, or given by the type the list is expected to have. An item of another type is a compile error at that item.
- `break` and `continue` can't leave a list literal's `for`, since each round gives an item: they are compile errors there (`wrong-place`, 13.6). To leave an item out, put an `if` around it. A loop inside the body may still use them for itself. `return`, `try` and `fail` work as in any expression.
- A `for` here takes no label and no `on cores` or `on threads`: a compile error (`wrong-place`, 13.6).
- Its length is known only while running, so the list is not a literal with a count (above): where a limited type is expected, it is made with `try`, as a plain list is.

```kavach
const rows = [[1, 2], [3, 4]]
const evens = [for row in rows { for n in row { if n % 2 == 0 { n } } }]   // [2, 4]
const lines = [for l in ["a", "b"] {
    const shout = l + "!"
    shout
}]                                                                       // ["a!", "b!"]
const bad: [String] = [for n in [1, 2] { n }]       // compile error: expected `String`, found `Int`
```
