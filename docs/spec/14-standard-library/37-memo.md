# 14.37 std.memo

A **`Memo`** keeps a function's last result, and gives it again while the function is asked about the same input. A UI framework uses it to skip drawing a part of the screen whose props didn't change. `std.memo` is written in Kavach (`stdlib/memo/memo.kav`) ([decision 0197](../../decisions/0197-std-memo.md)).

```kavach
use std.memo

type Row {
    label: String
    count: Int
    on_click: fn() -> Int
}

fn draw(row: Row) -> String {
    `{row.label}: {row.count}`
}

fn main() {
    const open = () => 1
    const row = memo.new(draw)
    print(row.call(Row(label: "Inbox", count: 3, on_click: open)))   // runs `draw`
    print(row.call(Row(label: "Inbox", count: 3, on_click: open)))   // the kept result
    print(row.call(Row(label: "Inbox", count: 4, on_click: open)))   // runs `draw`: `count` changed
}
```

| Function or method | Gives |
|---|---|
| `memo.new(f: fn(P) -> R) -> Memo<P, R>` | A memo of `f` that keeps nothing yet |
| `m.call(props: P) -> R` | The kept result when `props` is the same as the last call's props; otherwise `f(props)`, which is kept for the next call |

The rules:

- **The same props** are equal ones, as `==` says (1.8), at every depth, with one exception: a function inside the props is the same only when it is the same function value. That is a copy of the one given last time, or the same function keeping no values: a named function, named again, or a lambda that uses no variable and no `self`, made again from the same place. A lambda that keeps values, made again, is a new function value even when the values are equal, so it counts as changed:

  ```kavach
  fn handler(n: Int) -> fn() -> Int { () => n }
  fn plain() -> fn() -> Int { () => 2 }

  // the same:  `save` and `save`, `plain()` and `plain()`, `h` and a copy of `h`
  // changed:   `handler(2)` and `handler(2)`: each keeps its own `n`
  ```
- **Only here.** Comparing functions this way is `std.memo`'s alone. Everywhere else, `==` and `!=` on a function, or on a value that holds one, stay a compile error (1.8).
- **One result is kept**, the last one: a call with other props runs `f` and keeps the new result in its place.
- **Copies share what is kept.** A `Memo` holds a `Shared` (6.2), so a copy of it, a field holding it, or a task given it, sees the same last result. So a module constant can't hold one (1.13): make it in `main`, or where the framework keeps its parts.
- **`f` runs outside the lock.** Two tasks calling at once with new props may both run `f`; the result of the one that ends last is kept. `f` may do anything a function may, `uses` and all, but it can't fail: a function that can fail gives a union or an optional instead.
- **A NaN** in the props never equals itself (1.8), so props holding one always run `f`.

`std.memo` is in the standard library, not a package (14's rule), because comparing functions as the same value needs the compiler: a package's `==` can't compare them at all (1.8).

Chosen 2026-12-08, for a maintainer's review: the names `memo.new` and `m.call`; one kept result rather than several; `f` without errors; and a lambda that keeps no values, made again, counting as the same function (decision 0197).
