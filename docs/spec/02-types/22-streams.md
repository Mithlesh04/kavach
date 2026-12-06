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

*Not built yet:* `fs.lines` and `fs.chunks` still give the types `Lines` and `Chunks`, which only a `for` reads (14.3), and a response's `stream` takes only a reader of `fs.chunks` (14.11); those two names go when streams take their place. Also not built: `r.body_chunks()`, `json.items`, slices of a stream, failed reads sent to the statement's `try` or `catch`, endless ranges refused as streams, the errors for printing, comparing and indexing a stream and for a stream in a written list type, and, in native code, `flat_map`, `enumerate`, `contains`, `index_of`, `min`, `max` and `join` on a stream, and a step kept in a value instead of read where it is written.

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
- `sum`, `count`, `any`, `all`, `find`, `find_index`, `contains`, `index_of`, `min`, `max`, `for_each`, `join` and `to_list()` read it, and so does a `for`.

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

A slice's parts count from the start, and its step is above 0. `#k` and a negative step need the whole stream, so they are compile errors that say to write `.to_list()` first; a computed step below 1 panics. The other list methods are compile errors too, with the same help: `len`, `s[i]`, `first`, `last`, `sort`, `sort_by`, and the grouping and statistics of 14.2. So are printing a stream and comparing two with `==`.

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

print(longest(["asha", "ravindra"]))        // 8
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

Giving a stream to a variable, a parameter or a field gives it away: the old name can't be read after that. A record that holds a stream, as a `Response` does (14.11), is given away the same way. Only paths that can run one after the other count: reading a stream in each arm of an `if` reads it once.

A stream can be held by a variable, a parameter, a function's result and a record's field. In a list, dict, set or tuple, or used by a lambda or a task, it is a compile error for now (Open questions).

## When a read fails

A source that can fail (a file, a network body, JSON text) sends a failed read to the `try` or `catch` written on the call that opened it, when the stream is read in that same statement: in a `for` header (14.3), or by a chain that ends in a method that reads it. The items before the failure have been worked on.

```kavach
const errors = try fs.lines("server.log").count(l => l.contains("ERROR"))   // a failed read returns its FsError
```

A stream kept and read in a later statement, or given to a function, has no such place: a failed read is then a panic, as 14.3 says of a reader kept in a variable.

## Ranges that never end

A range that never ends (`a..infinity`, 1.8) is not a stream for now. Given where a `Stream<Int>` is expected, it is a compile error, as every use of it but a `for` and a slice with an end is (1.8).

## Open questions

- **An endless range as a stream.** `(1..infinity)` given where a `Stream<Int>` is expected, ended by a slice or by a `for` with `break`, fits a stream well. Allowed, or kept to a `for` (1.8)?
- **Read errors in the type.** A stream given to a function panics on a failed read. A type that carries its error (`Stream<String> ! FsError`, or a second type parameter) would let the function pass the error on instead.
- **Streams in other values:** in lists, dicts, sets and tuples, used by a lambda, or handed to a task.
- **`r.read_body()`** (14.11) does the job of `r.body_chunks()` a piece at a time. One way for one job says it should go once streams are built.
