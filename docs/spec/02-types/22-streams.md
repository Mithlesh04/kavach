# 2.22 Streams

A `Stream<T>` is a source of `T`s that arrive one at a time: a file's lines, an HTTP body's pieces, the items of a JSON array, a channel's values. Only the item being worked on is in memory, so a source of any size needs about as much memory as one item ([decision 0177](../../decisions/0177-streams.md)).

```kavach
use std.fs

fn main() ! FsError uses Fs, Console {
    const errors = try fs.lines("server.log").count(line => line.contains("ERROR"))
    print(errors)
}
```

A stream gives the same items, in the same order, with the same errors, in the interpreter and in native code.

*Not built yet:* the 1 GB check (2.25) of `to_list()` on a stream whose length isn't known before it is read: today the list grows until the machine's memory runs out.

## Where streams come from

| Source | Gives |
|---|---|
| `fs.lines(path)`, `fs.chunks(path, size)` (14.3) | a `Stream<String>`, a `Stream<Bytes>` |
| `r.body_chunks()` on an HTTP request (14.11) | a `Stream<Bytes>` |
| `json.items<T>(source)` (2.12) | a `Stream<T>`: the items of a JSON array, read from a `Stream<Bytes>` |
| a list `[T]`, a range, a channel's `Receiver<T>` (9.4) | a `Stream<T>`, where one is expected (below) |

## Methods

A stream has the list methods that read the items in order (2.2, 14.2), with the same names:

- `map`, `filter`, `flat_map`, `enumerate` and slices `s[a:b:step]` give a new stream. Nothing is read yet.
- `sum`, `count`, `any`, `all`, `find`, `find_index`, `contains`, `index_of`, `min`, `max`, `for_each`, `fold`, `join` and `to_list()` read it, and so does a `for`.

**Each item goes through every step before the next item is read.** This is how a stream differs from a list: on a list, each step runs over the whole list before the next step starts (6.1).

```kavach
fn seen(x: Int) -> Int {
    print(`read {x}`)
    x
}

const s: Stream<Int> = [1, 2]
for x in s.map(seen) {
    print(`got {x}`)          // read 1, got 1, read 2, got 2
}
for x in [1, 2].map(seen) {
    print(`got {x}`)          // read 1, read 2, got 1, got 2: a list's steps keep their order
}
```

A method that has its answer stops reading. `any`, `all`, `find`, `find_index`, `contains`, `index_of`, the end of a slice and a `for` left by `break` leave the rest of the source unread: `s[:10]` reads at most ten items.

A slice's parts count from the start, and its step is above 0. `#k` and a negative step need the whole stream, so they are compile errors that say to write `.to_list()` first; a computed step below 1 panics (`the step of a stream's slice must be above 0`), when the slice is written. A computed start below 0 is before the first item, and a computed end below 0 leaves nothing. The other list methods are compile errors too, with the same help: `len`, `s[i]`, `first`, `last`, `sort`, `sort_by`, and the grouping and statistics of 14.2. So are printing a stream and comparing two with `==`.

```kavach
const names = try fs.lines("names.txt")
print(names.sort())         // error: `sort` needs every item: write `names.to_list().sort()` to keep them all in memory
```

## A list is a stream; a stream is not a list

Wherever a `Stream<T>` is expected (a parameter, a field, a variable whose type is written), a list `[T]`, a range of `T` or a `Receiver<T>` can be given. The stream reads it item by item, with no copy, and the list doesn't change. A receiver gives values until its channel is closed and empty, as `for v in receive` does (9.4). So one function serves a list, a file and a channel:

```kavach
fn longest(names: Stream<String>) -> Int {
    names.map(n => n.len()).max() ?? 0
}

print(longest(["anna", "giovanni"]))        // 8
print(longest(try fs.lines("names.txt")))   // the file is read line by line
```

A stream given where a list `[T]` is expected is a compile error that says to write `.to_list()`. Keeping a whole source in memory is always written down:

```kavach
fn shortest(names: [String]) -> Int { … }

shortest(try fs.lines("names.txt"))             // error: a `Stream<String>` is not a list: write `.to_list()` to keep all of it in memory
shortest(try fs.lines("names.txt").to_list())   // the whole file, in memory
```

`to_list()` asks for a list, so it builds one, whatever the source. `(1..10_000_000_000).to_list()` is a list of ten billion `Int`s: it panics, as asking for more than 1 GB in one go does (5.6), or, where the program handles it, fails with a `MemoryError` whose message names the chain that reads the range with no list (5.10).

## Read once

A stream is read once. Reading it again (a second method, a second `for`, or a read in a loop that comes round again) is a compile error that says to keep it with `.to_list()`. A method that gives a new stream reads the one it was called on, so `s.map(f)` followed by `s.count(g)` reads `s` twice.

```kavach
const lines = try fs.lines("app.log")
const errors = lines.count(l => l.contains("ERROR"))
const warnings = lines.count(l => l.contains("WARN"))   // error: `lines` was read on line 2, and a stream is read once: keep it with `const kept = lines.to_list()`
```

Giving a stream to a variable, a parameter or a field gives it away: the old name can't be read after that. A record that holds a stream, as a `Response` does (14.11), is given away the same way. After `const same = feed` or `total(feed)`, `feed.items` is a compile error, while `feed.name` can still be read; `print(feed)`, a standard library function such as `json.of(feed)` and an `inout` argument give nothing away. A stream in a record's field is read once too: a second `feed.items` is a compile error, until `feed.items` or `feed` is given a new value. Only paths that can run one after the other count: reading a stream in each arm of an `if` reads it once.

A stream can be held by a variable, a parameter, a function's result and a record's field. In a list, dict, set or tuple, or used by a lambda or a task, it is a compile error for now (Open questions), as is a type that says so: `[Stream<Int>]`, `(Int, Stream<Int>)`.

## When a read fails

Reading a file, a network body or JSON text can fail half way. The items before the failure have been worked on. What happens then depends on where the stream was opened:

| How the stream is opened and read | A failed read is |
|---|---|
| In one statement: `try fs.lines(path).count(f)`, or `for line in try fs.lines(path)` | An error, which goes to that `try` or `catch`, or to the `ok` and `err` arms of a `match` on the chain (4.3) |
| Opened in one statement, kept or given to a function, and read later | A panic |

To handle a failed read, open and read in one statement:

```kavach
const errors = try fs.lines("server.log").count(l => l.contains("ERROR"))   // a failed read is an FsError here

const lines = try fs.lines("server.log")                // this `try` handles only the opening
const more = lines.count(l => l.contains("ERROR"))      // a failed read is a panic here
```

The reason: a `try` handles what goes wrong while its call runs. In the second form that call has ended before the first line is read.

The steps' functions may fail too (3.3): the stream's error and theirs must then be one type (5.2). A `for` whose header has `try` or `catch` around such a chain works the same way: `for line in try fs.lines(path).map(l => l.trim())`.

**A stream inside another.** `try json.items<Order>(try fs.chunks(path, 65_536)).count(f)` opens two streams, each with a `try` of its own. Broken JSON goes to the first `try`, whose call reads the items. The second `try` handles only the opening of the file: it has ended by the time the file is read, so a failed read of the file is a panic (for a maintainer's review).

**A step kept in a value.** Steps need not be read where they are written: `json.items<Order>(src.map(f))` gives the stream `src.map(f)` to a function, and a function may return one. Its items still go through every step one at a time, when the stream is read.

A kept step's function may fail. The `try` or `catch` around the steps finds no error then, as no step has run yet: a step that fails when the stream is read later is a panic, as a failed read is (above).

```kavach
const numbers = texts.map(t => try Int(t)) catch e => return   // no step has run: `catch` finds no error
const total = numbers.sum(n => n)    // panic: a step of this stream failed: `x` is not a valid Int
```

## Ranges that never end

A range that never ends (`a..infinity`, 1.8) is not a stream for now. Given where a `Stream<Int>` is expected, it is a compile error, as every use of it but a `for` and a slice with an end is (1.8).

## Open questions

- **An endless range as a stream.** `(1..infinity)` given where a `Stream<Int>` is expected, ended by a slice or by a `for` with `break`, fits a stream well. Allowed, or kept to a `for` (1.8)?
- **Read errors in the type.** A stream given to a function panics on a failed read. A type that carries its error (`Stream<String> ! FsError`, or a second type parameter) would let the function pass the error on instead.
- **Streams in other values:** in lists, dicts, sets and tuples, used by a lambda, or handed to a task.
- **`r.read_body()`** (14.11) does the job of `r.body_chunks()` a piece at a time. One way for one job says it should go once streams are built.
