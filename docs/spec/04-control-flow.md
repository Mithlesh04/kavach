# 4. Control Flow

## 4.1 if / else

`if` is an expression. Conditions must be `Bool`; there is no "truthiness".

A condition written with `=` (`if x = 4`) is a compile error that says to write `==`: `=` sets a variable, and only as a statement (1.8). The same holds for `while`.

```kavach
if stock == 0 {
    print("Sold out")
} else if stock < 5 {
    print(`Only {stock} left`)
} else {
    print("In stock")
}

const label = if paid { "paid" } else { "due" }
```

An `if` whose value is used needs an `else`: without one, it has no value when its condition is false, so that is a compile error. This holds for the last line of a function with `->` too, even when the `if` ends in a `return`.

```kavach
fn sign(n: Int) -> Int {
    if n < 0 { return -1 }      // error: this `if` has no `else`, so it has no `Int` when its test fails
}
```

The same holds for every path to the end of a function with `->`, and of a block whose value is used: it gives a value, or leaves with `return`, `fail`, `panic`, `break` or `continue`. A path that ends with a `const`, an assignment or a loop that can end gives none, and is a compile error. `while true` and `for i in 0..infinity` with no `break` out of them never end, so nothing is needed after them.

```kavach
fn size(n: Int) -> String {
    if n > 9 {
        const big = n          // error: this branch ends here without a `String`
    } else {
        "small"
    }
}

fn first_square_over(n: Int) -> Int {
    let i = 0
    while true {               // never ends but by its `return`
        i += 1
        if i * i > n { return i * i }
    }
}
```

## 4.2 if let

Runs a block only when an optional has a value:

```kavach
if let user = find_user(id) {
    print(user.name)
} else {
    print("No such user")
}
```

`else if` may be followed by `let` too. The tests are tried in order, as in any `if`:

```kavach
if let user = find_user(id) {
    print(user.name)
} else if let guest = find_guest(id) {
    print(`{guest.name} (guest)`)
} else {
    print("No such user")
}
```

A pattern that fits every value of the type takes the value apart right there, as in `const` (1.12): a tuple's, a record's or a list's. One that may not match, such as a union's variant, is a compile error (`wrong-place`, 13.6) that says to use `match`.

```kavach
const first = [("Anna", 31), ("Liam", 27)].first()     // (String, Int)?
if let (name, age) = first {
    print(`{name} is {age}`)                           // Anna is 31
}
```

## 4.3 match

`match` compares a value against patterns, top to bottom. It must cover every possible case, so adding a new variant to a union shows you every place to update.

```kavach
const text = match shape {
    Shape.Circle(radius) => `circle of radius {radius}`
    Shape.Rect(width, height) if width == height => `square of side {width}`
    Shape.Rect(width, height) => `{width} by {height} rectangle`
}
```

Arms are separated by a line end or a comma, so short arms fit on one line; a comma after the last arm is allowed:

```kavach
const word = match n { 0 => "none", 1 => "one", _ => "many" }
```

**An arm may run an assignment,** as a `select`'s arm may ([9.10](09-concurrency/10-select.md)), when the `match` is a statement: `Event.Stop => done = true`, with `+=` and the others too (a maintainer, 2026-12-16). It needs no braces. Such an arm gives no value, so a `match` whose value is used can't have one: `const n = match …` with an arm `x => total = x` is a compile error.

```kavach
match event {
    Event.Stop => done = true
    Event.Add(amount) => total += amount
    Event.Show => print(total)
}
```

Patterns:

| Pattern | Matches |
|---|---|
| `42`, `"ok"`, `true` | That exact value |
| `Status.Paid` | A union variant, always with its union's name (2.6) |
| `Shape.Circle(radius)` | A variant, binding its field |
| `Shape.Rect(width: w, height: _)` | Binding a field under another name, ignoring one |
| `Customer(name, age)` | A record of that type, binding its fields as a variant pattern does |
| `s: String`, `_: Int`, `v: Int \| String` | A member of an inline union, or several, by its type (2.6); the type an interface value (2.15) or an `Unknown` (2.23) holds |
| `1..=9`, `0.5..2.5`, `'a'..='z'` | A value in a range of numbers, of any number type (2.1), or of characters, which count by their code points. `0..10` matches 9.5 of a `Decimal` |
| `(0, y)` | A tuple |
| `none` | A missing optional |
| `ok(value)` / `err(e)` | Success or failure of a call that can fail (chapter 5) |
| `_` | Anything |
| `1 \| 2`, `Pay.Card(id) \| Pay.Cash(id)` | What any of the patterns matches |
| `pattern if condition` | A pattern plus an extra check (a guard) |

A pattern's brackets may go over several lines and end with a comma, as any brackets may ([1.1](01-basics/01-source-files.md#11-source-files)).

**One arm may have several patterns,** with `|` between them (a maintainer, 2026-12-31). It runs when any of them matches, and the first that does gives the names their values. A guard comes after the last one and counts for all of them. A `|` may end a line or start the next one.

```kavach
match pay {
    Pay.Card(id, _) | Pay.Cash(id) => `paid, order {id}`,
    Pay.Open => "open",
}
const size = match n { 1 | 2 | 3 => "few", 10..20 | 30 => "some", _ => "many" }
```

- All of an arm's patterns bind the same names, each of one type; anything else is a compile error that names what differs. Write `_` for a part the arm doesn't need.
- Each pattern counts when `match` checks that every case is covered, and one that can never match is a warning ([4.7](#47-code-that-never-runs)).
- `|` goes between an arm's whole patterns, not inside one: `(1, x) | (2, x)`, not `(1 | 2, x)`.
- A name, `_` or `err(e)` takes every value by itself, so beside `|` it is a compile error: it goes in an arm of its own.

**A record pattern** is written like a variant pattern, with the record's type name (a maintainer, 2026-11-28), and with its module's name for another module's record, as a variant is: `orders.Order(id, amount)`. Every value of the type fits its shape, so it matches unless a field inside it is a pattern that doesn't (`Point(x: 0, y)`) or its guard fails; an arm with neither covers the type. It works anywhere a pattern does, inside a variant too. A field private to another module (10.1) can't be named in it.

```kavach
match c {                                        // c: Customer
    Customer(name, age) if age >= 18 => `adult {name}`,
    Customer(name) => `child {name}`,            // covers every Customer
}
match parcel {                                   // parcel: Box<Point>, a `Full(item: Point)` or `Empty`
    Box.Full(item: Point(x: 0, y)) => `on the axis at {y}`,
    Box.Full(item) => "elsewhere",
    Box.Empty => "empty",
}
```

Covering every case looks inside nested variants, tuples and records: arms cover one when, between them, they cover every mix of its parts' cases. So `(true, _)`, `(false, true)` and `(false, false)` cover a `(Bool, Bool)`, and a `match` that leaves `(false, true)` out is an error that names it. A `match` on an optional may list `none` and the variants of the value inside, which match a present value:

```kavach
match parcel {                                   // parcel: Box<Shape>, a `Full(item: Shape)` or `Empty`
    Box.Full(item: Shape.Circle(radius)) => …,
    Box.Full(item: Shape.Rect(width, height)) => …, // with the arm above, covers every `Box.Full`
    Box.Empty => …,
}

match found {                                    // found: Shape?
    Shape.Circle(radius) => …,                   // a present circle
    Shape.Rect(width, height) => …,
    none => …,
}
```

In a `match` on an optional, a name arm after the `none` arm takes the value inside, so its type is `T`, not `T?`:

```kavach
match found_age {                                // found_age: Int?
    none => "unknown",
    age => `{age + 1} next year`,               // age: Int
}
```

Every other pattern on an optional, a value, a range, a tuple's or a record's, matches a present value that fits it, and leaves `none` to an arm of its own. Inside a tuple or a record, a name after a `none` pattern keeps its type: `(none, n)` then `(a, n)` leaves `a` an `Int?`.

```kavach
const pair: (Int, Int)? = (3, 4)
print(match pair {
    (0, y) => y,
    (x, y) => x * y,                             // every present pair
    none => 0,
})                                               // 12
```

**Fields in a pattern** are taken by position (`Shape.Rect(w, h)`), or by name with `field: pattern` (`Shape.Rect(width: w)`). A bare name that is one of the fields' names takes that field, wherever it stands: `Shape.Rect(height)` binds the height. One pattern uses one way: mixing such a name with names taken by position is a compile error, since it reads wrong: `Shape.Rect(height, w)` would take the height twice. `_` is not a name, so it may stand beside field names, for a field the arm doesn't need.

```kavach
Shape.Rect(width, height) => …                   // by name
Shape.Rect(w, h) => …                            // by place
Shape.Rect(height, width: w) => …                // by name: `w` is the width
Shape.Rect(width, _) => …                        // by name: `_` is not a name
Shape.Rect(height, w) => …                       // error: `height` is a field's name, `w` a place
```

An arm may leave instead of giving a value: `return`, `fail`, `break` or `continue`. The `match` then has the value of the arm that was taken, and the code after it runs only when one that gives a value was:

```kavach
const amount = match share {
    Share.Full => price,
    Share.Half => price / 2,
    Share.Escalate => return "escalate",    // leaves the function
}
```

## 4.4 for

```kavach
for name in names {
    print(name)
}

for i in 0..10 {
    print(i)            // 0 to 9
}

for (name, age) in ages {      // in insertion order (2.2)
    print(`{name} is {age}`)
}

for (index, name) in names.enumerate() {
    print(`{index}: {name}`)
}
```

The loop's name (`name`, `(index, name)`) is a `const` for each turn: assigning to it is a compile error, as are names taken by a `match` or `catch` arm and a lambda's parameters. A `for` walks the list as it was when the loop began: items pushed while it runs are not visited (`for x in xs { xs.push(x * 10) }` turns `[1, 2]` into `[1, 2, 10, 20]`).

A loop over `0..=xs.len()` that reads `xs[i]` gets a warning: its last turn reads `xs[xs.len()]`, one past the last item, and panics. Write `0..xs.len()`, or `for x in xs`. A loop that changes `xs`, or reads it at another index, gets none.

```kavach
for i in 0..=items.len() {     // warning: `i` reaches `items.len()`, one past the last index
    print(items[i])
}
```

`_` discards the value, to repeat without using it:

```kavach
for _ in 0..3 {
    knock()
}
```

The loop's name may take each item apart, as `const` does (1.12): a tuple, a list, a record or dict in `{ … }`, or a record pattern with its type's name. A pattern that may not match, as `Shape.Circle(radius)`, is a compile error that says to use `match` inside the loop.

```kavach
for Point(x, y) in points {
    print(x + y)
}
for [name, role = "guest"] in [["Anna", "admin"], ["Liam"]] {
    print(`{name ?? "?"}: {role}`)         // a list may be shorter, so `name` is a `String?`
}
for {title, price} in books {
    print(`{title}: {price}`)
}
for [1, second] in pairs { … }             // error: an item may not be 1
```

**Counting with no end.** `for i in 0..infinity { … }` counts `0`, `1`, `2`, … until a `break`, `return` or `fail` leaves the loop (1.8). Writing `infinity` says an endless loop is meant, as `while true` does (4.7), so it gets no warning. The count is an `Int`: counting past its largest value panics, as `i + 1` would (5.6). It runs on one core: with `on cores` or `on threads` (4.9) it is a compile error.

```kavach
for attempt in 1..infinity {
    if connect() { break }
    print(`attempt {attempt} failed, trying again`)
}
```

## 4.5 while

```kavach
let attempts = 0
while attempts < 3 {
    attempts += 1
}
```

Use `while true { … }` for an endless loop.

## 4.6 break and continue

`break` leaves the innermost loop. `continue` skips to its next iteration.

A loop may have a label, a name and a colon before `for` or `while`, and `break` and `continue` may name it, to leave or go on with an outer loop ([decision 0054](../decisions/0054-loops-can-have-labels.md)):

```kavach
outer: for row in grid {
    for cell in row {
        if cell < 0 {
            continue outer       // the next row
        }
        if cell == target {
            break outer          // leaves both loops
        }
    }
}
```

- A label names a loop around the `break` or `continue`, in the same function: a lambda's body is a function of its own, so a `break` inside one can't reach a loop outside it.
- A `break` or `continue` with no loop around it, in the same function, is a compile error (`wrong-place`, 13.6).
- A loop's own test, range or list isn't inside that loop: a `break` or `continue` in one (`while (if done { break } else { true })`) is for the loop around it.
- Naming a label that isn't around it is a compile error (`unknown-name`, 13.6) that lists the ones that are. Two loops around each other can't share a label (`duplicate`).

## 4.7 Code that never runs

Code that can never run is almost always a mistake, made under pressure and found much later. The compiler warns about three kinds, each with what to change:

- **A `match` arm that can't match**: it comes after an arm that matches everything (`_`, or a name), or its pattern is the same as an earlier arm's, or a value or a range that lies inside an earlier arm's range (`5` after `1..=9`; but not `9..10` of a `Decimal`, which holds 9.5). The earlier arm always wins.
- **An `else if` that can't be true** when the branches before it are false: its condition compares the same variable with a number in a way an earlier condition already covers (`x > 20` after `x > 10`), or repeats an earlier condition.
- **A `while` loop that never ends**: its condition reads only variables the loop never changes, and nothing inside leaves it (`break`, `return`, `fail` or `try`). `while true { … }` says an endless loop is meant, so it gets no warning.

The arm and the branch have one right fix: take them out. The editor's quick fix does it for one, and `kavach fix <files or folders>` for all of them (10.4). Only the arm or the branch goes: what else is on its line stays (12.7).

```kavach
if score > 10 {
    print("good")
} else if score > 50 {      // warning: never true: `score > 50` means `score > 10`, taken above
    print("great")
}

let n = 0
while n < 10 {              // warning: never ends: `n` doesn't change in the loop
    print(n)
}
```

## 4.8 Blocks given to a call

A few standard library functions run a block inside something they set up, and end it however the block ends ([decision 0107](../decisions/0107-traces-and-metrics.md)): `log.span("checkout") { … }` runs the block as one span of a trace (14.12), `random.seeded(42) { … }` draws the block's random numbers from a seed (14.15), and `gpu.on(device) { … }` runs the block's GPU work on one GPU (15.6).

```kavach
const total = log.span("checkout") {
    const cart = try load_cart(user)
    cart.sum(item => item.price)
}
```

- The block is a plain block, not a lambda (3.3): `try`, `return`, `break` and `continue` act as they would without the call, and it can change the variables around it.
- The expression's value is the block's value.
- What the function set up ends when the block ends: by its value, an error, a `return`, a `break` or a panic.
- The block starts on the same line as the call's `)`.
- Only the standard library functions that say so take a block. A block after any other call is a compile error, and so is one of these calls without its block.

## 4.9 Where a loop runs

Every loop runs on one core, in order, as in C, Go, Rust and JavaScript. `on` before one `for` says where its rounds run instead ([decision 0126](../decisions/0126-loops-on-one-core-unless-on-cores.md)):

```kavach
for i in 0..n { out[i] = f(i) }                 // one core, in order
on cores for i in 0..n { out[i] = f(i) }        // all the program's cores
on cores(2) for i in 0..n { out[i] = f(i) }     // at most 2 of them
on threads(8) for i in 0..urls.len() {          // waiting work: up to 8 rounds wait at once
    sizes[i] = download_size(urls[i])
}
rows: on cores for row in 0..h { … }            // a label comes first
```

- **Which loops are spread today.** `on cores` allows it; it isn't a promise of speed. A built program spreads a loop when it has many rounds and its body is a sum of simple steps or fills the slots of a list the same function made. The range's ends are worked out once, before the loop, so `0..n`, `0..n * 2` and `0..xs.len()` spread alike. Other loops may run on one core for now, with the same result. `KAVACH_PAR_LOG=1 kavach build` (10.11) names each loop it spread, and each loop with many rounds it left on one core: `[par] main: the loop on line 12 runs on one core`.
- **`on cores` gives the one-core result.** Each round may write only its own slot of a list (`out[i]`, where `i` is the loop's name, or the index in `for (i, x) in xs.enumerate()`), its own row of a grid kept in one list (`grid[i * w + j]`, the parts in any order, inside `for j in 0..w`, where `w` is a whole number written in the code, a `const` or a parameter, so it can't change), and add whole numbers into a `let`: `total += n`, `total = total + n`, or a sum kept modulo a number written in the code, `total = (total + n) % 1_000_000_007` (native code spreads that one only where it proves no part is negative, so the order can't change it). Anything else in its body is a compile error that says why: `print` (its order would change), I/O, other changes outside the round, a float `+=` (the adding order changes the bits). What it reads is unrestricted.

```kavach
fn shade(w: Int, h: Int) -> [Int] {
    let grid: [Int] = List.capacity(w * h)
    for _ in 0..w * h {
        grid.push(0)
    }
    on cores for row in 0..h {
        for col in 0..w {
            grid[row * w + col] = row + col      // row `row` is this round's alone
        }
    }
    return grid
}
```

A list is written one way in a loop: its own slots or its rows, with one `w`. Written both ways, two rounds could reach the same item, so it is a compile error.
- **`on threads(n)` is for waiting work:** its rounds run at the same time, each in a task of its own as `spawn thread` makes it (9.8), at most `n` at once; before round `i` starts, round `i - n` is waited for, as `parallel_map` does (9.3). A round may do I/O, and what rounds print or write happens in the order of their turns (9.7). It follows the same rules as `on cores` for what it changes: each round gets copies of the values it reads (9.5), and its slot writes and whole-number sums are applied when it is waited for, in round order, so the loop's result is the one-core result. A panic in a round panics in the loop when that round is waited for. A loop whose body leaves early (`break`, `return`, `fail`, `try`) runs its rounds one after another.
- **It covers that loop only.** A loop nested inside runs on one core in each round unless it has its own `on`; when both levels do, they share the cores.
- **Leaving early works as on one core.** `continue`, `break`, labels, `return`, `fail` and `try` are allowed: the first round in order that leaves decides, and rounds after it change nothing.
- **How many cores:** `cores` is all the program may use (`[run] cores` in `kavach.toml`, or `KAVACH_CORES`, which wins when both are set; all of the machine's by default, never more than a container or CPU affinity allows). `cores(n)` asks for at most `n`; more than exist uses all it may. A count of 0 or less, in `cores(n)` or `threads(n)`, is a compile error when written as a number: a literal, or a `const` set to one, as `const workers = 0`. Worked out while running, it is a panic. `KAVACH_CORES` must be a whole number of 1 or more: `0` or text that isn't a number stops the program at its start, before `main` runs, with an error that names it and exit code 2. `KAVACH_SERIAL`, when set, wins over it: it is `KAVACH_CORES=1`. `threads(n)` may exceed the cores, as its rounds mostly wait, up to `[run] threads` (256 by default) in all: when that many rounds of all the program's `on threads` loops run, a loop waits for its own oldest round before starting another, and a loop with none running still starts one, so nested loops can't wait for each other forever.
- `while` can't take `on`: each round depends on the one before. `on`, `cores` and `threads` are names everywhere else.
- `on` also goes before a value, for library work and the GPU (15.2): `on cores(1) numbers.sort()` works the value out with library work (a big `sort`, a matrix `@`) on at most 1 core, `on cpu particles.map(step)` keeps its GPU maps on the CPU, and `on gpu(1) particles.map(step)` runs them on GPU 1. It covers the one value after it, its whole chain of calls (`on cores xs.sort().len()`) but no operator after that, as a minus does (1.8), and gives the same value as without it: `on cores xs.sum(f)` spreads a list's sum over the cores with exact part sums, so even a float sum has the same bits (14.2, [Grouping and statistics](14-standard-library/02-built-in-methods.md#grouping-and-statistics)). A count of 0 or less is a compile error when written as a number (a literal or a `const`), a panic when worked out while running. `on gpu(n)` numbers the GPUs from 0, as `system.gpus()` lists them; a negative number written in the code is a compile error, and choosing a GPU needs `uses Gpu` (15.6).

```kavach
const sorted = on cores(1) numbers.sort()    // library work on 1 core
const bright = on cpu pixels.map(shade)      // a `gpu fn`'s map, on the CPU
```

## Open questions

None right now. Decisions are recorded in [0013](../decisions/0013-core-language-decisions.md).
