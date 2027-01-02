# 6. Memory

Memory is **automatic by default** and gives you **more control when you ask for it**. There is no garbage collector and no pause.

| Level | You write | Use for |
|---|---|---|
| 1. Automatic | nothing | Almost all code |
| 2. Shared state | `Shared<T>`, `Weak<T>` | State that several parts of the program change |
| 3. Arenas | `arena { … }` | Hot loops, parsers, request handling: many short-lived values |
| 4. Unsafe | `unsafe { … }` | Hardware, C interop, hand-tuned data structures |

## 6.1 Level 1: automatic

### Values, not references

Every type is a value. Assigning or passing a value never makes two variables share it:

```kavach
let a = [1, 2, 3]
let b = a
b.push(4)
// a is still [1, 2, 3]
```

This removes a whole class of bugs ("who else changed my list?") and makes concurrency safe (chapter 9).

**Coming from JavaScript, Python, Java or C#.** There, a list or object is a reference: `b = a` gives the same object a second name, so changing `b` changes `a`. In Kavach, `b` gets its own value:

| You write | JavaScript, Python | Kavach |
|---|---|---|
| `let b = a`, then `b.push(4)` | `a` changes too | only `b` changes |
| `const d = {"numbers": a}`, then `a.push(4)` | `d` sees the change | `d` keeps what it was given |
| `let grid = [row, row, row]`, then `grid[0][0] = 5` | every row changes: they are one list | only the first row changes |
| a function pushes onto the list it was given | the caller's list changes | a compile error, unless the parameter is `inout` (3.9), which the function's signature shows |
| two threads change the same list | a data race, unless a lock is used | each task has its own copy (9.5); only `Shared` is shared, and `update` takes its lock |

**A change that is lost.** The habit the other way round is to take an item out of a list and change it, expecting the list to change. When a `let` copies an item of a list or dict, or a field, and the copy is changed and never read again, the change can't matter, so it is a warning that says where to make it:

```kavach
let todos = [Todo(id: 1, done: false), Todo(id: 2, done: false)]
let t = todos[0]
t.done = true             // warning: `t` is a copy of `todos[0]`, and nothing reads it after this change: write `todos[0].done = true`
todos[0].done = true      // changes the list
if let i = todos.find_index(t => t.id == 2) {
    todos[i].done = true  // changes the item that was found
}
```

What `find`, `find_last`, `first` and `last` give is such a copy too, with `?? default` after it or not. There is no warning when the copy is read later, anywhere in a loop around the change, in a lambda or a task, or by its type's `drop`.

The bugs this rules out are real and common. The official guides of those languages warn about each one:

- A "copy" that isn't one: changing `y` after `y = x` changes `x` too ([Python FAQ](https://docs.python.org/3/faq/programming.html#why-did-changing-list-y-also-change-list-x)).
- Rows that are one list: `[[None] * 2] * 3` makes three references to one row, so setting one item sets it in every row ([Python FAQ](https://docs.python.org/3/faq/programming.html#how-do-i-create-a-multidimensional-list)).
- A default value shared by every call: `def f(a, L=[])` keeps adding to the same list, call after call ([Python tutorial](https://docs.python.org/3/tutorial/controlflow.html#default-argument-values)). In Kavach a function can't change a value it was given, so this can't happen.
- Shallow copies: spread, `slice()` and `Object.assign()` copy the outer object only, so a change to a nested object shows in both ([MDN](https://developer.mozilla.org/en-US/docs/Glossary/Shallow_copy)). React asks programs to treat state as read-only for this reason, because a changed object it isn't told about isn't shown ([react.dev](https://react.dev/learn/updating-objects-in-state)).
- Data races: two threads change the same value at once. In one case the Go team describes, a buffer shared by mistake silently corrupted data, with no error and no panic ([Go blog](https://go.dev/blog/race-detector)).

**Why Kavach chose values.** A value changes only through the name that holds it, so code can be read one function at a time, by people and by AI tools alike. Tasks on many cores can't race on data they don't share. The cost is small: nothing is copied until something changes (next section). Swift chose the same for its arrays, dictionaries and strings, for the same reasons ([Swift.org](https://www.swift.org/documentation/articles/value-and-reference-types.html)).

**One exception, asked for by name.** A tensor made with `tensor.view_bytes` from a file mapped with `fs.map` reads its numbers where the file is, so another program's writes to the file can show in it (14.33, 14.3). Inside the program it is still a value: its first change copies it.

**When you want the sharing on purpose,** say so; each case has its own way:

| You want | Write |
|---|---|
| two names for one list | `const a = Shared([2, 3])` and `const b = a`: copying a `Shared` copies the handle, not the list. Change it with `b.update(list => list + [4])`; `a.get()` then gives `[2, 3, 4]` (6.2) |
| a dict entry that follows a variable | put the `Shared` in the dict: `const nums = Shared([2, 4])`, `const d = {"numbers": nums}`; after `nums.update(l => l + [6])`, `d["numbers"]?.get()` gives `[2, 4, 6]` |
| a function that changes the caller's list | an `inout` parameter (3.9): `fn add(inout xs: [Int]) { xs.push(1) }`, then `add(a)` changes `a` |
| rows that are one row | a list of the same `Shared`: `const row = Shared([0, 0])`, `const grid = [row, row, row]`; a change through `grid[0]` shows through `grid[2]` |
| tasks or threads changing one value | a `Shared`, whose `update` takes its lock, so no change is lost (6.2, 9.5) |
| a changed copy | nothing to write: `let b = a` already is one |

```kavach
const a = Shared([2, 3])
const b = a                       // the same list, seen from two names
b.update(list => list + [4])
print(a.get())                    // [2, 3, 4]
```

**Changing what a value holds.** A change goes through the name that holds the whole value, which must be a `let`:

| You write | What happens |
|---|---|
| `rows[i].push(x)` | changes the list at index `i` (an index out of range panics) |
| `order.lines.push(x)` | changes the record's field |
| `ages[name].push(x)`, `ages[name] += [x]` or `ages[name] = v` | changes or sets the value under that key; a missing key panics for `push` and `+=`, naming it (2.2) |
| `ages[name].len()` | a compile error: reading a dict gives an optional (`none` when the key is missing, 2.2), so the error says to write `ages[name]?.len()` or `(ages[name] ?? []).len()` |
| `let copy = ages[name] ?? []`, then `copy.push(x)` | changes only `copy`: the dict keeps its own list |

### How it stays fast

Copying everything would be slow, so the compiler avoids it:

1. **Ownership is inferred.** When a value is used for the last time, it is *moved* instead of copied.
2. **Reference counting under the hood.** Large values are shared internally and counted. The compiler removes most count updates at compile time.
3. **Copy-on-write, reused in place.** A value is copied only when it is changed *while* someone else still holds it. If nobody else holds it, it is changed in place. So `text += part` or `items.push(x)` in a loop copies only what is added, not the whole value each time. This holds for a list or map in a field or an item too, and through `inout` (3.9): `state.items.push(x)`, `rows[i].push(x)`, `cells[cell_of[i]][k] = v`, `rows[pick()].pop()` and `state.names[k] = v` change it where it is, whatever the keys are worked out from. A variable made again from its own parts lets go of them too: `shape = match shape { Shape.Circle(points) => Shape.Circle(points: points + [p]), … }`, when no arm reads `shape` or leaves early. So does a record made again with one of its collections longer: `c = c with { items: c.items + [x], n: c.n + 1 }` adds `x` where the list is, also as what a function or lambda gives back, and so does `c.items = c.items + [x]`. And so does a variable given to a function that gives its new value, `xs = add(xs, x)`, when the function ends with such a change to its parameter, or with `xs + [x]`; and to a variable whose method gives its new value, `log = log.add(x)`, when the method ends with such a change to `self`; with `try` before the call too. A function may end so in a branch of an `if` or a `match`, or in a `return`: the other ways out change nothing. What is added may call something, and so may the other fields, as in `log with { rows: log.rows + [row(log.next)], next: log.next + 1 }`: they are worked out in the order written, from the record as it was. No call may change the record, by an `inout` parameter or an `inout self` method, and a built-in method called on a part of it may only be `len` or `is_empty`. The program has no type with a `drop` (6.1). Otherwise the collection is copied, and the result is the same.

4. **Chains joined into one loop.** A chain of methods over a list or a range runs as one loop that builds no list between its steps, in the interpreter and in native code alike ([decision 0177](../decisions/0177-streams.md)). Its steps are `map`, `filter`, `flat_map`, `enumerate` and slices `[a:b:step]`, and it may end in a method that reads the result (`sum`, `count`, `any`, `all`, `find`, `min`, `max`, `for_each`, …) or in a `for` over it. Its value is the one the steps give in turn, over the list as it was when the chain ran:

   ```kavach
   let xs = [1, 2, 3]
   const ys = xs.map(x => x * 2).filter(x => x > 2)   // [4, 6]
   xs.push(10)
   // ys is still [4, 6]
   ```

   Only values nobody can name are skipped. A named value is a list: `const sq = xs.map(f)` can be passed, stored or indexed, and a chain that ends in a step (`xs.map(f)`) gives its list, built once. `to_list()` asks for a list, so it builds one. A list too big for one go panics (1 GB, 5.6), or fails with a `MemoryError` where the program handles it (5.10), but a list that is never built can't be too big, so a chain over a range of any size needs no more memory than one item:

   ```kavach
   const total = (1..10_000_000_000).map(i => i % 7).sum(x => x)   // one loop, no list
   const all = (1..10_000_000_000).to_list()                       // panics: more than 1 GB in one go
   ```

   **What keeps today's order.** Joining never changes what a program prints, writes or gives, which error or panic comes, or what happens before it. The exact rule, where the body of a `for` over the chain counts as its last step:

   - A step is *quiet* when its function only computes: it uses no capability (8.1), not even a default one such as `Console` for `print`, and it doesn't log (14.12), read the clock or random numbers, change a `Shared` value (6.2), use a channel (9.4), or start or wait for a task. It may fail and panic. Every other step is *loud*, and so is a `for` body that changes a variable declared outside the loop.
   - Quiet steps always join. When one fails or panics, the chain gives what the steps in turn would: the error or panic of the first step in the chain that fails or panics on any item, at its first such item. A step that stops early (`any`, `all`, `find`, the end of a slice, a `for` left by `break`) doesn't spare the steps before it: what they would fail or panic on past that point still fails or panics.
   - A loud step joins only when no other step in its chain is loud, none can fail or panic, and none after it stops early. Otherwise the chain is cut around it, as written: the steps before it build their list, it runs over all of that list, and builds its own.

   ```kavach
   const n = xs.map(x => x * 2).filter(x => x > 10).count(x => x % 3 == 0)   // quiet: one loop
   for x in xs.map(x => x * 2) {     // `x * 2` may overflow and the body prints: the list is built first
       print(x)
   }
   ```

   A stream's steps go item by item instead, loud or quiet: that is what a stream is (2.22).

   *Built so far:* the checker marks each step quiet or loud, and whether it can fail or panic, and both engines read that one answer. The interpreter joins `map`, `filter`, `flat_map` and `enumerate` over a list or a range, ending in a step or in `sum`, `count`, `any`, `all`, `find`, `find_index`, `find_last_index`, `for_each` or `fold`, loud steps as the rule above allows. Native code (LLVM and Cranelift builds) joins steps that only compute over a list or a range written where it is read, and an end that stops early; over such a range, `map` and `filter` steps that are quiet and can't fail join while the program is lowered, so they join with every optional pass off too (10.11). Both find a failure or panic by running the steps again, one at a time, with no lists. `any`, `all`, `find` and `find_index` stop at their answer when nothing can tell: their function and every step before it in the chain are quiet and can't fail or panic. `(1..10_000_000_000).map(i => i * 2).find(x => x == 4)` walks the whole range, as `i * 2` can overflow. In both engines a chain whose steps are all quiet and can't fail or panic is one loop too when a `for` goes over it, when a slice with written parts (`[:10]`, `[0:20:2]`) cuts it, when `min` or `max` reads its numbers, when `contains` or `index_of` reads its numbers, `Bool`s, `Char`s or text, when `first` or `is_empty` reads it, which stop at the first item, and when `len` counts it. These methods also join a chain with one step that can panic (`xs.map(x => x * 2).max()`): then the loop reads every item, also past the answer of `contains` or `first`, so the first item it panics on is the same. A function surely can't panic when it only reads names, fields and literals, compares, picks with `if` or `??`, divides by a constant, calculates with floats, makes a float of a number, writes numbers and text in text, or calls `len`, `is_empty`, `trim`, `starts_with` or `ends_with` on text. `join` reads the items as a list, as its text holds them all anyway. *Not built yet:* `for` and slices over a chain with a step that can fail or panic, the methods with two such steps, the ends over other items, and loud steps in native code, which run as written.

You never see any of this. You write simple value code and get performance close to hand-managed memory. **No optimization changes what a program does:** moving, sharing underneath, changing in place, joining loops, keeping a record in registers or spreading work over cores gives the same output, the same panics at the same lines and the same values in every copy as running each step on its own copies would. Native code and the interpreter are checked against each other on every conformance test, and chapter 6's tests change one copy through each optimized path and check the others.

What is counted, as the compiler does it today (a program can't tell the difference):

| Values | Where they live |
|---|---|
| Numbers, `Bool`, `Char` | In place: in a variable, or inside the value that holds them. Never counted, never freed on their own |
| Text, `Bytes`, `Decimal`, `BigInt`, lists, dicts, sets, records, tuples, unions, optionals of these, functions, interface values, `Shared`, tasks, channels, errors | One object each, which counts its holders and is freed when the count reaches zero |

A holder is anything that keeps a value: a variable, a list or record it is inside, a lambda that uses it (3.3), a task. A record a function never shares may never become an object at all: its fields stay in place, like numbers.

### Freed immediately, predictably

A value is freed the moment its last use ends. Types that hold resources can run cleanup by implementing `Drop`:

```kavach
type TempFile: Drop {
    path: String

    fn drop(self) uses Fs {
        remove_file(self.path) catch _ => {}
    }
}
```

`drop` may need capabilities, like any function. They count as needed wherever a value of the type is **created**, so `TempFile(path: p)` requires `Fs`. Code that only receives a `TempFile` needs nothing extra.

**When `drop` runs.** A value of a type that implements `Drop`, or that holds one (a record, tuple or list with such a value inside, or an error made from one, 5.3), lives until the end of the block that holds it, even after its last use. So a guard works as written:

```kavach
type Guard: Drop {
    name: String

    fn drop(self) uses Console {
        print(`released {self.name}`)
    }
}

fn work() uses Console {
    const g = Guard(name: "data")   // never read again
    print("working")                // still guarded
}                                   // prints "working", then "released data"
```

- At the end of a block, the values it made drop in the reverse order they were made: the last made drops first.
- `return`, `break`, `continue` and `fail` end the blocks they leave: those blocks' values drop right then, in the same order.
- A function's parameters drop when its call ends, after the values of its block, the last parameter first. What only a lambda or a task still holds drops the last made first too, when the lambda is let go of or the task ends.
- A generic type can implement `Drop` too (`type Box<T>: Drop`): every instance (`Box<Int>`, `Box<String>`) runs the same `drop`. So can a union (`type Lock: Drop = Held(name: String) | Free`), with `drop` in an `extend`: it runs for every variant.
- A value made without a name (a temporary, as in `print(Door(name: "x").name)`) drops at the end of its statement, after every call in it: in `pay(lock("account").name, 500)`, the lock is released when `pay` has returned. So does one given to `_` (`const _ = Guard(…)`), since `_` names nothing; a warning says so, as this is almost always meant to keep the value: name it `_guard` instead. What a pattern skips or doesn't name goes then too: the second part in `const (a, _) = pair()`. What an `if let` or a `match` looks at is made in that statement, so it drops after the block that ran; what an `if`'s condition makes drops as its block starts. Several values made so in one statement drop in the order they were made, and what a lambda makes so drops as the lambda ends.
- Giving a variable a new value drops the old one there, unless something else still holds it.
- Copies are the same value (6.1): `drop` runs once, when the last holder's block ends. A value returned from a function is held by the caller. Changing a copy makes it a value of its own, which drops on its own.
- A lambda that uses a `Drop` value holds a copy (3.3), and so does an interface value made from one (2.15): each lives, like any holder, to the end of the block that holds it.
- An `inout` parameter is a copy too (3.9): while the call runs, the caller's variable still holds the old value. When the function gives the parameter a new value, the old one drops when the call returns.
- After `drop` returns, the value's fields are freed. `drop` runs once per value, in every way of running a program (`kavach run`, `run --native`, `kavach build`).
- A panic in another task, or in an agent's handler, runs the `drop`s of what the calls it stops held, before the task ends; a panic in the main task ends the program and runs none (5.6). Native code on macOS runs none yet ([decision 0160](../decisions/0160-a-panic-frees-what-its-task-held.md)).
- A program ended by `cli.exit`, Ctrl+C, a closed terminal or `SIGTERM` (5.8) runs no `drop`s either; 5.8 says how to clean up then, with `cli.on_stop`:

```kavach
use std.cli

fn main() uses Fs, Env {
    const scratch = TempFile(path: "scratch.txt")
    cli.exit(1)         // ends here: `scratch` isn't dropped, so the file stays
}
```

Other values are still freed the moment their last use ends: nothing can tell. (A `Shared` lives to the end of its block too, since a `Weak` can tell, 6.2; so do a channel's ends, since a sender can tell when every receiver is gone, 9.4; and so does a connection, a listener or a file read as a stream, which closes when its last holder ends, 14.10.)

Files, sockets and locks close at a known point. There is no "eventually, when the collector runs".

**No `delete`.** There is no `delete` (C++), `del` (Python) or `= null` (JavaScript) to free a variable's memory. The compiler already frees a value at the earliest safe moment, and a `delete` could only add a use after it. To free memory sooner, stop using the value, give the variable a new value, or end the block that holds it:

```kavach
let rows = load_rows()          // a large list
const total = rows.len()
rows = []                       // the old list is freed here
```

An arena (6.3) frees many values at once; `free` inside `unsafe` (6.4) gives back raw memory, as in C.

## 6.2 Level 2: shared state

When several parts of a program must see and change **the same** thing, say so explicitly:

```kavach
const counter = Shared(0)

counter.update(n => n + 1)      // safe from any task; locking is automatic
const now = counter.get()
```

- `Shared<T>` is the only way to get shared, mutable state. Seeing `Shared` in code tells readers "this is shared".
- A `Shared` is given only where its value's type is the same. Every copy sees one value, so one that may change through a wider type could stop fitting the narrower one: a `Shared<String<max: 4>>` given as a `Shared<String>` is a compile error, though a `String<max: 4>` fits a `String` (2.1). So is a `Shared<[Int]<max: 2>>` given as a `Shared<[Int]>`, and a `Weak` or a `Sender` (9.4) of a narrower type. A new one takes the type written: `const s: Shared<String> = Shared(code)`.

  ```kavach
  fn sign(note: Shared<String>) {
      note.update(n => n + ", Anna")
  }

  fn main() {
      const code: String<max: 4> = "soda"
      const kept: Shared<String<max: 4>> = Shared(code)
      sign(kept)                 // error: `sign` may put a longer text in it
  }
  ```

- A module constant can't hold a `Shared` (1.13): create it in `main` and pass it to the functions that use it.
- `update` holds the value's lock while its function runs, so updates from many tasks, on any number of cores, never lose one ([decision 0052](../decisions/0052-shared-update-holds-its-lock-and-never-waits.md)). The function may not wait: no channel `put` or `take`, no `.wait()`, no `sleep`, no network or file call, no `ask`. A wait in the function itself is a compile error. One reached through another function panics: ``can't wait inside `update`: the `Shared` value stays locked until its function returns. Get what the update needs first, then update``. A file call reached that way is the exception: it runs at once and keeps the turn (9.7). Get what the update needs first:

```kavach
const page = try fetch(url)
cache.update(c => c.merge({[url]: page}))     // not: cache.update(c => c.merge({[url]: try fetch(url)}))
```
- **An `update` that ends with a change makes it in place.** The `Shared` lets go of the value for the change, so a loop of such updates copies only what is added, whatever the value's size. The function's last step is then one of these, with `m` a variable set to the parameter `p` just before: `m.push(x)`, `m.add(x)`, `m.insert(…)`, `m.remove(…)`, `m.pop()`, `m[k] = x` or `m += x`, or to a field of a record with no `invariant`, `m.f = x`, `m.f += x`, `m.items.push(x)`, `m.names[k] = x` on a dict, `m.seen.add(x)` or `m.seen.remove(x)`; and then `m` (or `(m, result)` for `update_with`); or the function is just `p + x`, or `p with { f: x }` with one field, or `p with { … }` of several fields of which one or more grow, as in `c with { log: c.log + [x], n: c.n + 1 }` (6.1). `x` added to a list is a list of one item. Several such changes one after another are made in place too, when only the first can panic: the later ones aren't `insert`, `remove` or `pop` on a list or `m[k] = x` on one, and they work out no numbers, but for a number field they set or change (`m.count += 1`, of a type with no limits written) from fields the changes before leave alone. Such a number is worked out before the first change, so its panic comes while nothing has changed. Any other function works on a copy of what it changes. Either way `get` inside the function gives the value from before, and a panic leaves the value as it was:

```kavach
const log: Shared<[String]> = Shared([])
log.update(lines => {
    let more = lines
    more.push("started")     // no copy of `lines`
    more
})
log.update(lines => lines + ["ready"])     // nor here
```

- `update` gives the new value, read while the lock is still held; it may be left unused (3.7). `update_with` takes a function that gives a pair, the new value and a result, and gives the result: take something and know what you took, in one step ([decision 0095](../decisions/0095-shared-update-gives-a-result.md)):

```kavach
const next_id = Shared(1)
const id = next_id.update_with(n => (n + 1, n))     // 1, and next_id is 2
const total = counter.update(n => n + 1)            // the count now
```
- An `update` or `update_with` of a `Shared` inside its own `update` or `update_with` panics with "`update` was called inside its own `update`": the outer one would store its value over the inner one's change. Inside the function, `get` gives the value from before the `update`, and another `Shared` may be updated. Another task's `update` of the same value waits until this one ends:

```kavach
const count = Shared(1)
const other = Shared(0)
count.update(n => {
    other.update(m => m + n)      // fine: another `Shared`
    print(count.get())            // 1: the value before this `update`
    count.update(m => m + 10)     // panic: `update` was called inside its own `update`
    n + 1
})
```
- An `update` inside an `update` waits for its value's lock. If two tasks' `update`s would wait for each other, the task whose wait would close the circle panics with "these `update`s wait for each other", and the other goes on ([decision 0153](../decisions/0153-crossed-updates-panic.md)). Whether it happens depends on timing: if the two `update`s don't overlap, both end and nothing panics. Only tasks that compute on several cores at once can overlap: those started with `spawn cores` (9.8), which native code (`run --native` and every `kavach build`, with LLVM or Cranelift) runs on several cores, and the interpreter on one. Other tasks, the item tasks of `parallel_map` (9.3) among them, take turns at every effect, a `Shared` value's `update` included (9.7). So don't update two `Shared` values inside each other in both orders:

```kavach
fn cross(first: Shared<Int>, second: Shared<Int>) {
    first.update(n => {
        second.update(m => m + 1)
        n + 1
    })
}

const one = spawn cores cross(a, b)
const two = spawn cores cross(b, a)   // if they overlap: one task panics, the other ends both its updates
```
- `Weak<T>` points to a `Shared<T>` without keeping it alive. Use it for back-links (child → parent) so no cycle forms. `s.weak()` makes one; `w.shared()` gives the `Shared<T>` back while it lives, and `none` once it was freed:

```kavach
type Door {
    to: Weak<Room>            // a door doesn't keep its room alive
}

const hall = Shared(Room(name: "hall", doors: Shared(no_doors)))
const back = hall.weak()
if let room = back.shared() {
    print(room.get().name)    // hall
}
print(Shared(5).weak().shared() == none)   // true: nothing held the 5
```

- A `Shared`, or a value that holds one, lives until the end of the block that holds it, as a `Drop` value does (6.1). So what `w.shared()` gives depends on the blocks, as written, not on where a `Shared` was last used.
- Cycles can only form through `Shared`. There is no cycle collector: a leaked cycle is a bug to fix, and the report points straight to it. `kavach run` and `kavach test` report each `Shared` still alive when the program ends, which only a cycle can keep, with the line that made it; a native program does the same when run with `KAVACH_CHECK_LEAKS=1`, and otherwise pays nothing for it:

```text
leak: a `Shared` value made at rooms.kav:8 was never freed: a cycle keeps it
  make the link back a `Weak`, so no cycle forms (spec 6.2)
```

- After a task panicked, a native program leaves this report out: what the task's frames held is never let go of (6.1), `Shared` values among it, so one still alive at the end is no sign of a cycle.

## 6.3 Level 3: arenas

An arena is a block whose values can't outlive it: they are freed when it ends, at the latest. Each is freed as it would be anyway, when its last holder lets go: taking them all from one block of memory, freed at once, was measured on 2026-11-18 and gained too little, as plain blocks already allocate fast ([decision 0128](../decisions/0128-arenas-as-regions.md)).

```kavach
fn parse_all(lines: [String]) -> Summary {
    arena {
        const tokens = lines.flat_map(tokenize)       // thousands of small values
        summarize(tokens)                           // the result is copied out
    }                                               // everything else is freed here
}
```

- Values created inside an arena **must not escape** it. The compiler checks this.
- The way out is the block's value, and `return` and `fail`: each copies its value out (a maintainer's choice, 2026-12-02). Any other value made inside the arena that holds memory (text, a list, a dict, a set, a record, a union, `Bytes`, a lambda, a task), whether it went through a variable or not, can't be kept outside: assigning or storing it into something declared before the arena (a variable, a list, a `Shared`, an `inout` argument) is a compile error (`wrong-place`, 13.6) (a maintainer's choice, 2026-12-01). That holds for every arena the code is in, not only the innermost. What may be assigned out: a literal, which no run makes (`a = "update"`), and a number, `Bool` or `Char`, which is copied. Give anything else back as the block's value, or with `return` or `fail`, instead:

```kavach
let a = "name"
arena {
    a = "update"                    // fine: a literal
    a = "up" + "date"              // error: this text was made inside the `arena`
    const words = text.words()
    count = words.len()             // fine: a number is copied
}
const first = arena {
    const words = text.words()
    if words.is_empty() {
        fail ParseError.Empty(text: `no words in {text.len()} characters`)   // fine: copied out
    }
    `found {words.len()} words`     // the way out: the block's value
}
```
- Tasks spawned inside an arena may use its values. When the arena reaches its end, it waits for every task spawned in it to finish, then frees its values, so a task never sees them freed. (A function's own leftover tasks are cancelled when it returns, 9.2; an arena's are waited for, as their work is usually what the arena is for.)
- The value of the arena block, and the value of a `return` or `fail` inside it, is copied out automatically.
- Use an arena to make sure a step's values don't outlive it.

## 6.4 Level 4: unsafe

`unsafe` turns off safety checks for a block so you can work with raw memory:

```kavach
unsafe {
    const p: Ptr<UInt8> = alloc(1024)
    p.write(0, 255)
    free(p)
}
```

Inside `unsafe` you can use `alloc`, `free`, raw pointer arithmetic and calls to C. The type `Ptr<T>` itself is written anywhere: a variable, a field, a parameter or a result outside `unsafe` may hold a pointer, pass it on and compare it; only using what it points at is unsafe.

A `Ptr<T>` is the address of `T` values in memory Kavach doesn't manage, as C has it. `T` is a number, a `Bool` or a `Ptr`, the types C passes as they are (10.7), or a record of only those, which may also hold such records and C unions ([10.7](10-modules-and-packages/07-interop.md#system-apis-from-c)). Such a record is laid out as C lays out a `struct` with the same fields in the same order: each field at the next offset that is a multiple of its alignment (a number's size, or the largest alignment inside a record), and the whole padded to a multiple of its largest alignment; a record inside is laid out in its place as it is alone. A record read through a `Ptr` is checked against its `invariant`s, as a new record is (7.3). A `Ptr` to a function type is the address of a C function, called with `p.call(…)` (10.7).

```kavach
type Point {
    x: Int32
    y: Int32
}

unsafe {
    const ps: Ptr<Point> = alloc(2)         // 2 × 8 bytes, as C's struct { int32_t x, y; }
    ps.write(1, Point(x: 3, y: 4))
    print(ps.read(1).y)                   // 4
    free(ps)
}
```

| Operation | Does |
|---|---|
| `alloc(n)` | `n` values of `T`, set to zero, from C's `calloc`; the type comes from where the result goes (`const p: Ptr<Int32> = alloc(4)`); when nothing says it, a compile error (`arguments`, 13.6), as for `Ptr.from_int` |
| `free(p)` | Gives the memory back (C's `free`), so C code may free what Kavach allocated and the other way round, when both use the same C library ([10.7](10-modules-and-packages/07-interop.md#c-phase-2)) |
| `p.read(i)` | The `i`th value (from 0) |
| `p.write(i, v)` | Sets the `i`th value to `v` |
| `p.text()` | For a `Ptr<UInt8>`: a copy of the text there, up to the first zero byte, as C keeps text; `none` for a null pointer; bytes that aren't UTF-8 panic. For a `Ptr<UInt16>`: the same for UTF-16 text, up to the first zero unit, as Windows keeps it ([10.7](10-modules-and-packages/07-interop.md#system-apis-from-c)) |
| `p.text_ansi()` | For a `Ptr<UInt8>`: a copy of the text there in the system's ANSI code page, as Windows' `A` functions and C library keep it; on other systems the same as `p.text()` ([10.7](10-modules-and-packages/07-interop.md#system-apis-from-c)) |
| `p.bytes(n)` | For a `Ptr<UInt8>`: a copy of the `n` bytes there, as `Bytes`; `.text()` on them gives `none` for bytes that aren't UTF-8, where `p.text()` panics |
| `Ptr.from_int(n)` | The address `n`, for values C defines as numbers cast to pointers (SQLite's `SQLITE_TRANSIENT` is `-1`) |
| `p.call(a, b)` | For a `Ptr<fn(A, B) -> R>`: calls the C function at `p` with those types ([10.7](10-modules-and-packages/07-interop.md#system-apis-from-c)) |

C's pointer syntax works too, inside `unsafe`, for the same operations:

| Written | Is |
|---|---|
| `*p` | `p.read(0)`: the value `p` points at |
| `*p = v` | `p.write(0, v)`; `*p += 1` and the other changing assignments too |
| `p[i]` | `p.read(i)` |
| `p[i] = v` | `p.write(i, v)` |
| `p + n`, `p - n` | The address `n` values of `T` further on, or back: a `Ptr<T>` |

```kavach
unsafe {
    const p: Ptr<Int32> = alloc(3)
    *p = 7
    p[1] = 8
    const q = p + 2
    *q = *p + p[1]
    print(p[2])                   // 15
    free(p)
}
```

Two methods work on the address itself, for memory laid out in bytes, such as C's records of different sizes one after another:

| Method | Gives |
|---|---|
| `p.offset(n)` | The address `n` bytes further on (back for a negative `n`), as the same `Ptr<T>`; `p + n` counts whole values of `T` instead (a maintainer, 2026-12-06) |
| `p.cast<U>()` | The same address as a `Ptr<U>`, as C's `(U*)p`: the memory read as another type. `U` is a type a `Ptr` may point at; another, as `p.cast<String>()`, is a `type-mismatch` |

```kavach
unsafe {
    const words: Ptr<UInt32> = alloc(2)
    words[1] = 258
    print(words.offset(4).read(0))      // 258: 4 bytes on is the second UInt32
    const bytes = words.cast<UInt8>()   // the same 8 bytes, one at a time
    print(bytes[4])                     // 2: the low byte of 258, on a little-endian machine
    free(words)
}
```

Nothing is checked: an index past the end, a pointer used after `free`, or freeing twice is undefined behavior, as in C. That is why each of these is allowed only inside `unsafe { … }`. Pointers run in native code. Under `kavach run`, the interpreter stops at the first pointer operation (`alloc` too) as a panic does, with exit code 101 (5.8), and its message names `kavach run --native`:

```
panic: `alloc` works on raw memory, which runs in native code: run with `kavach run --native`
  at main.kav:3
```

Unsafe code is **opt-in per package** and always visible:

- A package must set `unsafe = true` in `kavach.toml` to use `unsafe` at all.
- `kavach audit` lists every package in your dependency tree that uses unsafe code.
- Wrap unsafe code in a small safe function and keep it in one place.

## 6.5 Hardware registers: volatile memory

A device's registers are memory with side effects: reading a status register can clear it, and writing a data register sends a byte. The compiler may merge, drop or reorder ordinary `Ptr` reads and writes (6.4), so registers are read and written with **volatile** operations instead ([decision 0145](../decisions/0145-volatile-pointer-access.md)):

```kavach
unsafe {
    const status: Ptr<UInt32> = Ptr.at(0x4000_4400)
    const data: Ptr<UInt32> = Ptr.at(0x4000_4404)
    while status.read_volatile() & 0x80 == 0 {}     // read again each round
    data.write_volatile(65)                          // sends "A"
}
```

| Operation | Does |
|---|---|
| `p.read_volatile()` | The value at `p`, read from memory each time it runs |
| `p.write_volatile(v)` | Stores `v` at `p`, each time it runs |
| `Ptr.at(address)` | The pointer to `address`, such as a register's address from the chip's manual; the same as `Ptr.from_int` |
| `p.address()` | The address `p` holds, as an `Int`: `Ptr.at(p.address() + 4)` is the register 4 bytes on, whatever its size |

- Each volatile read or write happens **once each time the program reaches it**, in program order with the other volatile reads and writes. The compiler never merges two of them, drops one whose value isn't used, or moves one past another.
- Ordinary memory reads and writes may still move around them, as in C. Volatile is not atomic, and not a way to share memory between threads: use `Shared` (6.2).
- A number, `Bool` or `Ptr` is one access of its size. A record is read or written field by field, in field order, each field one volatile access.
- The address must be a multiple of the value's size, as a register's is. Anything else is undefined behavior.
- Like every `Ptr` operation, they are allowed only inside `unsafe { … }`, and run in native code.

### Typed register blocks: `kavach svd`

A chip vendor describes its registers in a CMSIS-SVD file: each peripheral's address, each register's offset, size and access, and each field's bits. `kavach svd chip.svd` prints a Kavach module with a type for each peripheral and a method for each register and field, so code names `gpio.set_moder_moder5(1)` instead of masks and shifts. Save it in the project (`kavach svd chip.svd > src/chip.kav`); the package needs `unsafe = true`.

```kavach
use chip.{Gpioa, gpioa_address}

fn main() {
    const gpio = unsafe { Gpioa.at(Ptr.at(gpioa_address)) }
    gpio.set_moder_moder5(1)              // bits 10–11 of MODER; the others stay
    print(gpio.idr_idr5())                // a one-bit field is a Bool
}
```

- **Only making a block is `unsafe`**: `Gpioa.at(p)` takes a `Ptr<UInt8>`, which only `unsafe` code can make. The methods read and write through it with volatile operations, and are safe to call. A test gives memory of its own (`alloc(n)`) instead of the chip's.
- Each peripheral `NAME` gives a type in `PascalCase` and a constant `name_address`, its base address. A peripheral `derivedFrom` another uses that one's type.
- Each register `REG` gives `reg()`, its whole value, and `set_reg(v)`, as a whole number of its size (`UInt8` to `UInt64`). Each field `F` gives `reg_f()` and `set_reg_f(v)`. Setting a field reads the register, changes only the field's bits and writes it back. A field's value must fit its bits: `set_reg_f` has a `require` (7.1).
- A read-only register or field has no setter, and a write-only one has no getter. Setting a field of a write-only register writes the register's reset value with that field changed.
- A one-bit field is a `Bool`.
- A register with `dim` gives one register for each index (`CH%s` with `dim` 2 gives `CH0` and `CH1`).
- Names that are keywords get `_` at the end (`in_`). Not read yet: clusters and enumerated values; each skipped part is named in a comment in the module.

## Open questions

- Whether `any`, `all`, `find` and `find_index` stop at their answer when their function is loud or can fail or panic. Both engines call it on every item today (14.2 doesn't say), so a chain stops early only when nothing can tell.

- Mapping a device's registers into a program on Linux, through UIO or VFIO (`devices.map_registers(path, offset, size)`, behind a device capability, as serial ports are, 14.18), waits for a device to test it on.
- Clusters and enumerated values in `kavach svd`.

Decisions are recorded in [0013](../decisions/0013-core-language-decisions.md).
