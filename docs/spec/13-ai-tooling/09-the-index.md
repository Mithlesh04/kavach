# 13.9 Always ready: the index

In a project (10.3), `kavach query` and `kavach context` keep an index of the program in `.kavach/index`, at the project's root. Later calls answer from it without checking the program again.

```
cd my-app
kavach query find refund          # checks the project once and writes .kavach/index
kavach query callers refund       # answers from the index
kavach context orders.refund      # so does this
```

- **No file needed.** Inside a project, `query` and `context` work on the whole project when no file is given, like `run` and `check` (10.5). Paths in answers are relative to the current folder.
- **What it holds:** each file of the program with a hash of its text; every declaration with its module, file, line, signature, outline (13.3) and code, the capabilities it uses and the error type it can fail with; and every reference from the program's code, with the declaration it names and the function it is in. Everything `query` and `context` answer comes from it.
- **Always correct:** before answering, a tool compares the hashes of the project's files (and of `kavach.toml`) with the index. If a file was added, removed or changed, it checks the program again and rewrites the index. A program with errors gets no index: the tool shows the errors instead.
- **Only a cache:** deleting `.kavach/index` changes no answer, only how fast it comes. Its format belongs to the compiler and may change with any version.
- **Names with a module:** `orders.refund` is `refund` in the module `orders` (10.1); `Order.total` is the method `total` of `Order`; `orders.Order.total` is both. A plain name that several modules declare is an error for `context`, which lists the full names to choose from.
- A single file outside a project has no index: it is checked on every call.
