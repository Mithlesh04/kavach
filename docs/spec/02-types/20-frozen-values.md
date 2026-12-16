# 2.20 Frozen values

`x.freeze()` gives a `Frozen<T>`: a value whose fields and items never change, even in a `let`. `f.unfreeze()` gives a copy that can change. It works for every type: lists, dicts, records, and types a library didn't design ([decision 0141](../../decisions/0141-freeze.md)).

```kavach
let limits = {"cpu": 2, "memory": 512}.freeze()    // a Frozen<{String: Int}>
print(limits["cpu"] ?? 0)                         // 2: reading works as on the dict
limits["cpu"] = 4                                 // compile error: `limits` is frozen
let mine = limits.unfreeze()                      // a {String: Int} that can change
mine["cpu"] = 4
```

Values are already copies (6.1): no other code changes the value a variable holds. Freezing adds that the code holding the value can't change it either, so a library can hand out a value and know it stays as it was made. `pub(read)` fields (10.1) do the same for one field of a type the library declares.

## Reading and changing

Reading a frozen value works as on a `T`: its fields and items, the methods that don't change it, `for`, `print`, text, comparisons and `==`. A part read out is a copy of the part (6.1), and frozen too when the whole value is (see **Nested values**).

A frozen value prints, turns into text and encodes to JSON as its `T`, with nothing to say it is frozen: `print([1, 2].freeze())` prints `[1, 2]`.

Every change is a compile error (`cannot-change`, 13.6) that says to call `unfreeze()`: assigning a field or an item, `push` and the other methods that change a value (2.2), `+=` and the other `op=`, and passing it, or a part of it, to an `inout` parameter (3.9).

```kavach
type Order {
    id: Int
    lines: [String]
}

let order = Order(id: 7, lines: ["tea"]).freeze()
print(order.lines.len())        // 1
order.lines.push("cake")        // compile error: `order` is frozen, so it can't be changed with `push`: call `order.unfreeze()` for a copy that can change
order.id = 8                    // compile error, as above
let copy = order.unfreeze()
copy.lines.push("cake")         // fine: `copy` is a plain `Order`
```

- A `let` holding a frozen value may be given another frozen value of its type: `order = other.freeze()`. What the value holds stays fixed; the variable is still a variable.
- `f with { x: 1 }` gives a new value that isn't frozen (2.4), as `with` makes a new value.
- A plain `T` goes where a `Frozen<T>` is written, as a copy (6.1): `const f: Frozen<[Int]> = xs`, or `xs` given to a parameter `f: Frozen<[Int]>`. Changing `xs` later doesn't change `f`. A sealed `Frozen<T, K>` is made only by `.freeze(key: k)`, as only that gives it its key.

```kavach
let xs = [1, 2]
const f: Frozen<[Int]> = xs     // a frozen copy of `xs`
xs.push(3)
print(f)                        // [1, 2]
```
- Freezing a value that is already frozen, and unfreezing one that isn't, are compile errors.

## Nested values

`freeze()` freezes the whole value: every list, dict and record inside it. `freeze(nested: false)` freezes only its top level: its own fields and items can't be assigned, and nothing can be added to it or taken from it, but the values inside them may still change in place. `nested:` is written `true` or `false`, as it is part of the value's type. `unfreeze()` gives a copy that can change all the way down.

```kavach
let deep = [[0, 0], [0, 0]].freeze()
deep[0][1] = 5                  // compile error: `deep` is frozen, all the way down
let grid = [[0, 0], [0, 0]].freeze(nested: false)
grid[0][1] = 5                  // fine: the rows inside may change
grid[0] = [1, 1]                // compile error: `grid`'s own items are frozen
grid.push([1, 1])               // compile error: as above
```

A `Frozen<T>` written in a signature is frozen all the way down; one frozen only at its top level fits there too.

A part read out of a value frozen all the way down stays frozen: a field (`order.lines`), a tuple's part, an item or a slice (`xs[0]`, `xs[1:]`), a `for` loop's item, and a name a pattern takes it apart into, in `match`, `const` and `let`. Its type is `Frozen<P>`, so changing it is a compile error, and `unfreeze()` gives a copy of the part that can change. A part that can't change in place anyway (a number, text, a `Bool`, or a union whose variants hold no fields) keeps its plain type. A part of a sealed value is frozen without the key. The parts of a value frozen with `nested: false` are plain, as they may change.

```kavach
const order = Order(id: 7, lines: ["tea"]).freeze()
let lines = order.lines         // a Frozen<[String]>
lines.push("cake")              // compile error: `lines` is frozen
const id: Int = order.id        // fine: an `Int` can't change in place
let mine = order.lines.unfreeze()
mine.push("cake")               // fine: `mine` is a plain `[String]`
```

The same holds for what a method gives: an item, or a collection of items, that a method hands out of a value frozen all the way down is frozen too, as `xs[0]` is (a maintainer, 2026-12-06). So `xs.first()`, `xs.last()`, `xs.get(i)`, `xs.find(…)`, `xs.min()` and `xs.max()` give a `Frozen<T>?`, and `m.get(k)` a `Frozen<V>?`; `m.values()`, `m.keys()`, `xs.filter(…)`, `xs.sort()` and `xs.enumerate()` give a frozen list. One rule covers it all: anything taken out of a frozen value stays frozen, and `unfreeze()` gives a copy that can change. A result the call makes rather than takes out is plain: a count, a `Bool`, and a new collection that also holds what the call works out, such as the dict `m.map_values(f)` gives. Items of the frozen value inside such a collection stay frozen: `orders.group_by(f)` is a plain dict of plain lists of `Frozen<Order>` (for a maintainer's review). A part that can't change in place keeps its plain type, as above.

A method that puts two collections together follows the one it is called on: `union`, `intersection` and `difference` of a set, and `merge` of a dict. Called on a frozen value they give a frozen one, whatever the other is. Called on a plain value they give a plain one, with copies of the other's items:

```kavach
const base = Set.of("read").freeze()
const extra = Set.of("write")
let both = base.union(extra)            // a Frozen<Set<String>>, as `base` is
both.add("admin")                       // compile error: `both` is frozen
let mine = extra.union(base)            // a plain Set<String>
mine.add("admin")                       // fine
```

```kavach
const orders = [Order(id: 7, lines: ["tea"])].freeze()
let first = orders.first() ?? panic("no orders")   // a Frozen<Order>
print(first.lines)                      // ["tea"]: reading works
first.lines.push("cake")                // compile error: `first` is frozen
const ids = orders.map(o => o.id)       // a plain [Int]: `map` makes it
let mine = first.unfreeze()
mine.lines.push("cake")                 // fine: `mine` is a plain `Order`
```

A function given to such a method gets the items frozen too (a maintainer, 2026-12-07). In `orders.map(o => …)`, `orders.filter(o => …)`, `orders.sort_by(o => …)` and every other method that hands the items to a function, a built-in one or one added with `extend<T> [T]` (2.5), the function's parameter `o` is a `Frozen<Order>`. So nothing the function takes out of `o`, or makes from it, can change without `unfreeze()`, and `o.unfreeze()` gives a copy that can change. An item that can't change in place, such as an `Int`, keeps its plain type.

The list `map` gives is made by the function, so its type is what the function gives back: `orders.map(o => o.id)` is a plain `[Int]`, `orders.map(o => o)` a `[Frozen<Order>]`, and `orders.map(o => o.unfreeze())` a plain `[Order]`.

```kavach
const orders = [Order(id: 7, lines: ["tea"])].freeze()
const kept = orders.map(o => o)         // a [Frozen<Order>]
let open = orders.map(o => {
    let copy = o                        // a Frozen<Order>, as `o` is
    copy.lines.push("cake")             // compile error: `copy` is frozen
    copy
})
let mine = orders.map(o => o.unfreeze())
mine[0].lines.push("cake")              // fine: `mine` is a plain `[Order]`
```

A function whose parameter is written as a plain type, a lambda `(o: Order) => …` or a named function given as `orders.map(total)`, takes a frozen item only when it only reads that parameter, as any function given a frozen value does (see **Passing a frozen value**). One that keeps the item or gives it back is a compile error that says to write `Frozen<…>` for the parameter, or to call the method on `orders.unfreeze()`.

```kavach
fn total(o: Order) -> Int {
    o.lines.len() * 10                  // only reads `o`
}

fn keep(o: Order) -> Order {
    o                                   // gives `o` back
}

const sums = orders.map(total)          // fine: a plain [Int]
orders.map(keep)                        // compile error: `keep` gives `o` back
orders.map((o: Order) => o)             // compile error: this lambda gives `o` back
```

## Passing a frozen value

A `Frozen<T>` goes where a `T` is written only as an argument, and only to a function that **only reads** that parameter. The compiler knows which functions do. So a reading function stays plain, `fn total(o: Order) -> Int`, and still takes a frozen order, while no function can hand back a copy that can change.

A function only reads a parameter when every use of its name in the body reads from it:

- as the value before `.field`, `.0`, `[i]` or a slice;
- as the value a method that doesn't change it is called on, a built-in one or, when that method only reads `self`, one of the type's own;
- in `for`, an operator, a comparison, text, `with`, or a `match` whose arms don't take the whole value as a name;
- given to `print` and the other built-in functions, or as an argument to another function that only reads that parameter.

A part of the parameter that could change in place counts as the parameter: a field, a tuple's part, an item or a slice of it (`o.lines`), an item or a collection of items a method gives out of it (`o.lines.filter(…)`), and a name a pattern, a `for` loop or a lambda given its items takes it apart into. So `fn lines_of(o: Order) -> [String] { o.lines }` doesn't only read `o`, as it gives back a copy of `o.lines` that can change. A part that can't change in place, such as `o.id`, may go anywhere (for a maintainer's review).

Anything else, such as putting it in a `let` or `const`, a record, a list or a field, returning it, making it the function's last line or a lambda's, or passing it to an `inout` parameter, is not only reading: the function then has a copy that could change, or could give one back. A frozen value given to it is a compile error that says why, and how to fix it: call `unfreeze()`, or write `Frozen<T>` for the parameter.

```kavach
fn total(o: Order) -> Int {
    o.lines.len() * 10                  // only reads `o`
}

fn keep(o: Order) -> Order {
    o                                   // gives `o` back
}

const order = Order(id: 7, lines: ["tea"]).freeze()
print(total(order))                     // 10
keep(order)                             // compile error: `keep` gives `o` back, so a frozen `Order` can't go there: pass `order.unfreeze()`, or write `o: Frozen<Order>`
```

Anywhere else, such as a `let` or a field written as `T`, a frozen value is a compile error that says to call `unfreeze()`. Where a type is left to be worked out, as in `let copy = order`, or `fn same<T>(x: T) -> T` given a frozen value, the type worked out is the frozen one, so nothing is lost.

## Sealed with a key

`x.freeze(key: k)` seals the value: only `f.unfreeze(key: k)`, with a key equal to `k`, opens it. The key's type is part of the frozen value's type, written second: `Frozen<T, K>`. A library makes the key a value of a type of its own that no other code can make, so only the library unfreezes what it froze.

```kavach
// session.kav
type SessionKey {
    n: Int
}

const key = SessionKey(n: 1)

pub type Session {
    pub user: String
    pub roles: [String]
}

pub fn open(user: String) -> Frozen<Session, SessionKey> {
    Session(user: user, roles: ["reader"]).freeze(key: key)
}

pub fn promote(s: Frozen<Session, SessionKey>) -> Frozen<Session, SessionKey> ! Error {
    let changed = try s.unfreeze(key: key)
    changed.roles.push("admin")
    changed.freeze(key: key)
}
```

```kavach
// main.kav
use session

fn main() ! Error {
    const s = session.open("anna")
    print(s.roles)                       // ["reader"]: other modules read it
    const t = try session.promote(s)
    s.unfreeze()                         // compile error: `s` is sealed with a key: only `unfreeze(key: …)` opens it
}
```

A wrong key is caught two ways:

- **While compiling, by its type.** The key given to `unfreeze` must be of the type the value was sealed with. When that type is private to its module, only that module can name it, so code anywhere else that calls `unfreeze(key: …)` on the value is a compile error that names the module. A type that is `pub` but has a private field can't be made outside its module either (10.1).
- **While running, by its value.** A key of the right type that isn't equal (`==`, 1.8) to the one the value was sealed with is an error the program handles (5.1): `unfreeze(key: …)` can fail with an `Error` (5.5) that says the key is wrong, so it is written with `try`, `catch` or `match`. `unfreeze()` without a key on a sealed value, and `unfreeze(key: …)` on a value with no key, are compile errors (`arguments`, 13.6).

```kavach
const s = [1, 2].freeze(key: Key(n: 1))
const xs = s.unfreeze(key: Key(n: 2)) catch e => {
    print(e)                            // this key isn't the one the value was sealed with, …
    []
}
```

A `match` on a sealed value reads its parts in its arms, or names the whole value in every arm, which keeps it sealed. Both in one `match` is a compile error, as the name would hold the value without its key: name it in every arm, or unfreeze it first.

A sealed value carries its key while the program runs, but never shows it. It prints, turns into text, compares (`==` and the ordering operators), hashes and encodes to JSON as its `T`, everywhere: in generic code, inside other values (a record's field, a list's item, an optional, a dict's value) and in JSON. Only `unfreeze(key: …)` reads the key ([decision 0169](../../decisions/0169-sealed-values-as-a-record.md)).

```kavach
use std.json

type Key {
    n: Int
}

fn show<T>(x: T) {
    print(x)
}

fn main() {
    const a = [1, 2].freeze(key: Key(n: 1))
    const b = [1, 2].freeze(key: Key(n: 2))
    show(a)                             // [1, 2]: no key
    print([a] == [b])                   // true: only the values are compared
    print(json.stringify(a))            // [1,2]
}
```

A value frozen without a key is the plain value while running, and freezing and unfreezing it costs nothing.

## Open questions

None right now.
