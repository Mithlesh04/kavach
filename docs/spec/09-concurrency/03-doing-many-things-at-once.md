# 9.3 Doing many things at once

```kavach
const pages = urls.parallel_map(url => download(url), max: 10)
```

`parallel_map` runs the function on each item in a task of its own, at most `max` tasks at a time, and returns the results in the original order. Each task runs as `spawn thread` makes it (9.8), so in an LLVM build (`kavach build`) the items compute on several cores at once. Without `max` (or with 0), every task starts at once. Before it starts the task for item `i`, it waits for the task of item `i - max`, so the turns (9.7) are the same on every run.

Given a function that can fail, `parallel_map` fails with the first error in the items' order (5.2). A panic in an item's task is printed when it happens, as any task's is (9.1), and is then a panic where `parallel_map` was called: the call can't fail by its type, so there is no error to give back. Its message is "an item of `parallel_map` panicked:", then the task's message and where it happened. Rust's Rayon and Java's parallel streams pass a task's panic on the same way.

```kavach
const halves = [4, 0, 2].parallel_map(n => 8 / n)
// panic: division by zero
// panic: an item of `parallel_map` panicked: division by zero at main.kav:1
```
