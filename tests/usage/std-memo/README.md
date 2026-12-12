# std-memo

Usage cases for `std.memo`: a function's last result, kept while it is asked about the same props. Spec [14.37](../../../docs/spec/14-standard-library/37-memo.md).

Comparing functions as the same value is `std.memo`'s alone: everywhere else `==` on a function, or a value holding one, is a compile error (1.8). Those refusals are in [operators/compare](../operators/compare/README.md), and two of them here.

| Folder | Item | About |
|---|---|---|
| [new](new/README.md) | `std.memo.new` | a memo of a function |
| [memo-call](memo-call/README.md) | `std.memo.Memo.call` | the kept result, or a new one |

## Not covered yet

- Two tasks calling at once with new props: both may run `f`, and the one that ends last is kept (14.37). Which one that is depends on timing, so no case prints it.
