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
