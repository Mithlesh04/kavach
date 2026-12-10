# 0232. Streams the runtime makes: a function's, and a JSON array's

- **Status:** Proposed (taken as recommended, for a maintainer's review)
- **Date:** 2026-12-10
- **Changes:** spec [2.22](../spec/02-types/22-streams.md), [2.12](../spec/02-types/12-json.md) (`json.items`), [14.3](../spec/14-standard-library/03-fs.md) (`fs.lines`, `fs.chunks`), [14.11](../spec/14-standard-library/11-http/02-server.md) (`r.body_chunks()`, a response's `stream`); builds step 2 of [decision 0177](0177-streams.md)

## Context

Decision 0177 made `Stream<T>` the one type for sources read item by item. Its first part made lists, ranges and receivers streams, and kept `fs.lines` and `fs.chunks` as the types `Lines` and `Chunks`. Three sources were left: a file's lines and pieces as streams, a request's body (`r.body_chunks()`) and the items of a JSON array (`json.items<T>`).

A request's body is read by Kavach code in `std.http` (`r.read_body()`, a piece at a time), so its stream has to call Kavach code for each piece. A JSON array's items have to be cut out of pieces that end anywhere, even inside a string or a character, and decoded the same way in the interpreter and in native code.

## Decision

1. **`Lines` and `Chunks` go.** `fs.lines` gives a `Stream<String>` and `fs.chunks` a `Stream<Bytes>`; a response's `stream` is a `Stream<Bytes>?`. Native code already read both as readers, so only the types change.
2. **A stream made from a function**, for the standard library only: `net.pieces_id(next)` (a hook, spec 14.1) gives a stream whose items `next: fn() -> Bytes?` gives until it gives `none`. `r.body_chunks()` is `std.http` code over it and `r.read_body()`; a body read whole is one piece. Native code keeps such a stream as a `Pull` (`runtime/native/src/rt_streams.rs`): the runtime calls the function for each item.
3. **`json.items<T>` cuts the array in one place**, `kavach_runtime_core::json::Items`, which both engines use: bytes go in as they come, and an item's text comes out once it is whole, so only that item is kept. Each item is decoded as `json.decode<T>` decodes text, with the same limits; `max_bytes` holds for each item and is checked while it is read.
4. **`min` and `max` on a stream keep one item**: the best so far, picked from it and the next as the list's method picks from two, so a tie keeps the first and a type's own order is used. `join` keeps the items, as its text holds them all anyway.
5. **A failed read goes where the stream was opened**, when it is read in that statement (2.22): a method called on a stream that a call opens, and that call can fail, fails with the call's error, so `try fs.lines(p).count(f)` checks as one call that can fail. The interpreter notes, for each stream it opens, the `try` or `catch` being worked out; a failed read goes there while it still is, else it panics. Native code reads such a chain with `ReaderTryNext` and keeps the error as the call's (`pending_error`); a JSON array's stream sets its `JsonError` the same way. A stream opened by an inner `try`, as `try fs.chunks(…)` given to `json.items`, has had its `try` worked out by the time it is read: its failed read panics (for a maintainer's review).
6. **Steps kept in a value** (`json.items(src.map(f))`, a function returning `s.map(f)`) become, in native code, a closure that reads the stream and runs each item through the steps' functions, given to the runtime as a function's stream (point 2). `flat_map` and `enumerate` read where they are written are loops in the stream's loop.

## Consequences

- One function serves a list, a file, a request's body and a JSON array, with memory for one item.
- A syntax error inside an item gives its line and column within the item, and a problem's `path` starts at the item, not at the array (for a maintainer's review).
- `r.read_body()` and `r.body_chunks()` both exist; 2.22's open question on keeping one stays open.
- The hook is for `Bytes` only. Another source that needs it can widen it then.

## Alternatives considered

- **A general `Stream.from(f)` for every program.** Useful, but it is a new way to make streams that the spec doesn't have; a hook does the job without one.
- **`r.body_chunks()` as a channel fed by a task.** It needs a task per body and gives a task's failures no place; the function is simpler.
- **Splitting the array in each engine.** Two splitters can drift apart; one shared splitter gives the same items and errors everywhere.
- **Decoding the whole array, then giving its items.** Simple, but it needs memory for the whole array, which is what streams avoid.
