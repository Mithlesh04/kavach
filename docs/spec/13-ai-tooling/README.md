# 13. Tooling for AI: Fewer Tokens

AI assistants now write much of the world's code, and they pay for every token they read and write. Most of those tokens are spent on **finding and reading code**, not on writing the change. Kavach's goal: an AI assistant working on a Kavach codebase uses **at least 90% fewer tokens** than on the same codebase in another language, for the same task, with the same or better correctness.

This chapter defines the tools that make that possible. They work because Kavach code describes itself: a signature already says what a function takes, returns, can fail with, can touch, and promises (3.5). An assistant rarely needs the body.

Each section is a file of its own: new sections go at the end, with the next number.

| Section | File |
|---|---|
| 13.1 Where tokens go today | [01-where-tokens-go.md](01-where-tokens-go.md) |
| 13.2 Ask the compiler, don't read files: `kavach query` | [02-query.md](02-query.md) |
| 13.3 Signatures are the summary: `kavach outline` | [03-outline.md](03-outline.md) |
| 13.4 Exactly the context needed: `kavach context` | [04-context.md](04-context.md) |
| 13.5 Edit by name, not by text: `kavach edit` | [05-edit-by-name.md](05-edit-by-name.md) |
| 13.6 Errors that carry their fix | [06-errors-with-fixes.md](06-errors-with-fixes.md) |
| 13.7 Less to write | [07-less-to-write.md](07-less-to-write.md) |
| 13.8 One guide and one server for every AI tool | [08-guide-and-server.md](08-guide-and-server.md) |
| 13.9 Always ready: the index | [09-the-index.md](09-the-index.md) |
| 13.10 Measuring it | [10-measuring.md](10-measuring.md) |
| 13.11 When each part arrives | [11-when-each-part-arrives.md](11-when-each-part-arrives.md) |
| 13.12 Mistakes shown while you type: the language server | [12-language-server.md](12-language-server.md) |
| 13.13 Places: read and change any part | [13-places.md](13-places.md) |
| 13.14 Run a part and read what it gives | [14-run-a-part.md](14-run-a-part.md) |
| 13.15 Several commands in one call: `kavach do` | [15-several-commands.md](15-several-commands.md) |
| 13.16 Rules for AI tools in every project | [16-rules-in-a-project.md](16-rules-in-a-project.md) |

## Open questions

- Output format of `query`, `outline` and `context`: plain text (fewest tokens) or JSON (easiest to parse)? Possibly both, with text as the default.
- Which tokenizer to count with in the benchmark, since each AI model counts tokens differently.
- Should `context` also include the generated test cases of a function, so an assistant sees its behaviour without reading the body?
- Refreshing the index (13.9) as files change, from the language server or `kavach check --watch`, and only for the files that changed. Today one changed file means checking the whole program again on the next call.
- Checking file by file (13.12) is for a maintainer's review: a saved file, or a declaration changed, checks the whole program; a body changed checks its file against the others' declarations and the bodies it reaches. A finer rule, by function, would need the checker to keep its work between checks.
- For a maintainer's review (13.6, 2026-12-10, asked by the Swarm test corpus): changing a `pub(read)` field outside its module, and making a record with one there, are `private`, not `cannot-change`: the fix is the same as for a private name, a `pub fn` of the type's module, while `cannot-change`'s is to make the name a variable.
- For a maintainer's review (13.14, chosen 2027-01-01): the short forms `x`, `t`, `c` and `v` mean `--short` too, unlike those of 13.13, which are only another name; `--short` stops a program after 30 seconds, as `kavach mcp` does; the numbers 40, 10, 20 and 400; only the last output is kept.
- For a maintainer's review (13.13, chosen 2027-01-02): `edit text` refuses a text that is in the place twice, rather than change all; it takes a text, not a pattern, as what changes should be plain to see.
- For a maintainer's review (13.13, chosen 2027-01-01): a module's name wins over a declaration's in `move` and `delete`, while `read` lists both, as decision 0333 says; moving a declaration adds `pub` where another module now needs it, and says so; there is no `copy`, which the shell does. An edit may name some of the lines that were read, `orders:40-80#a3f1/52`, as measuring showed that a second read for its mark was a third of the cost (added 2027-01-01).
