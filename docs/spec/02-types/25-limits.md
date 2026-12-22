# 2.25 Limits

The language sets no limit on the size of a value or a type, other than the memory the program has and the 1 GB Kavach makes in one go (5.6) (a maintainer, 2026-12-08, [decision 0189](../../decisions/0189-usage-test-corpus.md)):

- how deep types nest: `[[[Int]]]`, a dict of lists of dicts;
- how many items a tuple holds, fields a record has, or variants a union has;
- how long a `String` or a `Bytes` is;
- how many items a collection holds when its type gives no `max` or `len` (2.2).

```kavach
const grid: [[[Int]]] = [[[1, 2], [3]], [[4]]]
const (_, _, _, _, letter, _, _, _) = (1, "a", 2.5, true, 'k', 7, 8, 9)
print(grid[0][1][0])          // 3
print(letter)                 // k
```

Running out of memory is never a crash or memory corruption. A call that 5.10 says fails with `MemoryError` ([decision 0183](../../decisions/0183-a-typed-error-for-big-allocations.md)) fails with it. Anywhere else it is a panic (5.6) with a clear message, as running out of stack is (3.8).

A project can still set its own limits, as 12.1 and 12.4 allow for files and functions.

### Deep and large JSON values

No JSON, read or written, crashes a program (3.8, 5.6).

- **Reading** text past a limit gives a `JsonError`: `TooDeep` for nesting, `TooLarge` for size. So does text cut off in the middle, however deep. A problem deeper than 2,000 bytes of path shows the start of its path, then `…`.
- **JSON text inside JSON text** is only text to the outer document. Each level is read by a call of its own, with that call's limits.
- **Writing** has no nesting limit of its own: `json.stringify` and `json.of` take any value the stack has room for, which is hundreds of thousands of levels. A value nested deeper is a panic, `stack overflow`, as it is to print, compare, hash or copy one. Letting go of a value works at any depth.
- **JSON text has at most 1 GB**, as other text made in one go (5.6). A longer one is a panic, `out of memory: JSON text of more than 1 GB`, before the text takes more memory, also for a small value that uses one part many times over. `json.of` has the same limit, on the text its `Json` would have. Write such a value in parts, one at a time, to a file or a response, and read it back with `json.items`.

Work on a value that may be too deep or too large goes in a task: `wait` gives the panic as an error (9.1), and the program goes on.

```kavach
fn text_of(doc: Json) -> String {
    json.stringify(doc)
}

const text = (spawn text_of(doc)).wait() catch e => {
    print(e)    // panicked: out of memory: JSON text of more than 1 GB: …
    "null"
}
```

When the machine itself has no memory left, the whole program ends, task or not (5.6). A program that reads data from outside keeps far from that with `max_bytes` and `json.items`.
