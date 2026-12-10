# 0177. Joined chains, then one `Stream<T>` type

- **Status:** Accepted (a maintainer chose 2026-12-06)
- **Date:** 2026-12-06
- **Changes:** spec [6.1](../spec/06-memory.md#61-level-1-automatic) (chains joined into one loop), new [2.22](../spec/02-types/22-streams.md) (streams), [2.12](../spec/02-types/12-json.md) (`json.items`), [14.3](../spec/14-standard-library/03-fs.md) (`fs.lines`, `fs.chunks`), [14.11](../spec/14-standard-library/11-http/README.md) (bodies)

## Context

A maintainer asked for work of any size to go item by item, without building whole lists in memory: `(1..10_000_000_000).map(f).sum(g)`, a file's lines, an HTTP body, a JSON array. It should save memory and time, and give the same results everywhere: the interpreter, native code, JSON, HTTP and arithmetic.

What there was:

- Every list method builds its list, and a range's methods act as the list of its numbers would (2.2). A list past 1 GB panics (5.6), so `(1..10_000_000_000).map(f).sum(g)` can't run.
- LLVM builds join some chains (the `fuse` pass): steps that only compute, run again as written when a check fails. The interpreter and Cranelift builds don't, so a program's memory use depends on how it is run.
- `fs.lines` and `fs.chunks` give the types `Lines` and `Chunks`, which only a `for` reads (14.3). A request's large body is read with `r.read_body()`, a piece at a time (14.11). JSON is decoded whole (2.12).

Two rules of the language shape the answer. Values are copies (6.1), so a list can be read any number of times and never changes under its reader. And no optimization may change what a program does, its panics included (6.1).

Other languages show the traps. A Python generator read a second time silently gives nothing. A Java stream used twice throws at run time. Rust's iterators are lazy only when written so (`.iter()`), and LINQ's queries run again each time they are read, so a query over a file reads the file twice.

## Decision

Both, in two steps.

1. **Joined chains (spec 6.1).** A chain of list methods over a list or a range (`map`, `filter`, `flat_map`, `enumerate`, slices, ending in `sum`, `count`, `any`, `find`, … or a `for`) runs as one loop with no list between its steps, in every engine. It is invisible: no new syntax. Only values nobody can name are skipped: `const sq = xs.map(f)` is still a list that can be passed, stored or indexed, and `to_list()` always builds one. A list that is never built can't be too big, so `(1..10_000_000_000).map(f).sum(g)` runs; `(1..10_000_000_000).to_list()` still panics past 1 GB. Steps join only where nothing can tell:
   - Quiet steps (they only compute; they may fail or panic) always join. A failure or panic is the one the steps in turn would give: the first step that fails or panics on any item, at its first such item.
   - A loud step (a capability, `print`, logging, the clock, random numbers, `Shared`, channels, tasks, or a `for` body that changes an outside variable) joins only when no other step is loud or can fail or panic, and none after it stops early. Otherwise the chain is cut around it, as written.

2. **One `Stream<T>` type (spec 2.22)** for sources that arrive piece by piece: file lines and chunks, HTTP bodies, JSON arrays read item by item (`json.items<T>(source)`), a channel's receiver, and a list or range given as one. It has the list's reading methods, with the same names (`map`, `filter`, `sum`, `count`, `[:n]`, `for`, …), and each item goes through every step before the next is read. `Lines` and `Chunks` become `Stream<String>` and `Stream<Bytes>`.

3. **Streams and lists in functions:**
   - a function that takes a `Stream<T>` also accepts a list (and a range or a receiver), read item by item without a copy;
   - a stream given where a list `[T]` is expected is a compile error that says to write `.to_list()`, so keeping everything in memory is always written down;
   - a stream is read once: reading it a second time is a compile error that says to keep it with `.to_list()`.

4. **Endless ranges.** `a..infinity` stays allowed only as a `for` head, and `(a..infinity)[:n]` (a maintainer's choice of 2026-12-06). An endless range given as a stream is left open (2.22's open questions); until then it is a compile error.

## Consequences

- A chain over a range or list of any size needs memory for one item, in the interpreter and in native code alike, and the same program runs in both.
- A function written once serves a list, a file, a request body, a JSON array and a channel.
- Memory use is always visible in the code: a whole source is in memory only where `.to_list()` is written.
- The checker must track streams as values that are read once and given away (a move check), and must know, for every step, whether it is loud and whether it can fail or panic. The interpreter and native code must join the same chains, from that one answer.
- Finding which failure comes first, without building lists, means running the quiet steps again, one at a time, when a chain fails or panics. It costs time only on that path.
- A read that fails in a stream given to a function, or kept for a later statement, panics, as a kept `fs.lines` reader does today. An error type on the stream is an open question.
- `Lines`, `Chunks` and a response's `Chunks?` field change type. There are no users yet, so nothing needs a shim.

## Alternatives considered

- **A stream turned into a list without a word** where a list is expected. Easy to write, but a 10 GB file would land in memory with nothing in the code to show it. The compile error with `.to_list()` keeps the cost written down.
- **Reading the source again on a second read.** A file can change between reads, and an HTTP body or a channel can't be read twice, so results would depend on the source; the hidden second read costs time too. A compile error is clearer.
- **An explicit `.stream()` only.** Every chain would need a word to save memory, most code would forget it, and the same chain would have two spellings. Joined chains give the saving with nothing to write.
- **Joined chains only.** A file, a body, a JSON array and a channel are not lists: chains alone can't read them item by item, and a function couldn't take "a list or a file's lines" with one signature.
