# 1.10 Printing

- `print(a, b, …)` writes its values to standard output on one line, a space between them, as Python's `print` does (a maintainer, 2026-11-27). Text is written as it is, other values as 1.11 shows them, and `print()` writes an empty line. It needs the `Console` capability, which `main` has (chapter 8).
- Two named arguments change the layout: `sep:` is the text between values (`" "` by default) and `end:` the text after the last one (a line end by default; written out, it is a template, `` end: `\n` ``, as quotes take no escapes, 1.7). Both are `String`s and are written by name, after the values. On a terminal, what `print` writes shows at once, even without a line end.
- `print` writes its line only after all its values are worked out (3.10), so a value that panics leaves nothing of its line written: `` print(`/{10 % zero()}`) `` writes no `/`.

```kavach
print("a =", a)                    // a = 1
print("name:", "Anna", 30, true)   // name: Anna 30 true
print(1, 2, 3, sep: ", ")          // 1, 2, 3
print("loading", end: "")          // loading, and the next print goes on this line
```

- `debug(…)` takes values, `sep:` and `end:` as `print` does. It prints them to standard error, after their file and line: the file's path from the folder you are in, as a panic shows it, a colon, the line, a colon and a space, then the values, so `debug(total)` prints `shop.kav:12: 42`, and `src/shop.kav:12: 42` in a project. It works anywhere, needs no capability, and is **removed from release builds**: `kavach run` prints it, native code (`kavach build`, `kavach run --native`) leaves it out, argument and all. So `debug(reveal(secret))` shows a secret while you develop and never in production.
- Since native code leaves the argument out, an argument that changes things changes them only under `kavach run`. So a `debug` whose argument uses a capability (itself or through a function it calls), gives a variable to an `inout` parameter or changes one in place (`queue.pop()`), uses a channel, or starts a task gets a warning that says to call it before `debug` and pass the result (a maintainer, 2026-12-23). An argument that only computes, such as `debug(total(cart))`, gets none.

```kavach
debug(save_order(order))   // warning: it would save only under `kavach run`
const saved = save_order(order)
debug(saved, total(cart))  // no warning
```
