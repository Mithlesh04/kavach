# 13.15 Several commands in one call: `kavach do`

Each call an assistant makes costs tokens of its own, and the answer of one is often typed back into the next. `kavach do "<commands>"` runs several, and passes on what was found:

```
kavach do "f ^total | r"                 # read every declaration whose name starts with total
kavach do "u orders.total | r"           # read every function that uses it
kavach do "e - && c && t orders" < new.txt  # change, then check, then test
```

| Between two commands | The next one runs |
|---|---|
| `a \| b` | On what `a` found |
| `a && b` | Only when `a` worked |
| `a ; b` | Always |

- **After a `|`** come `read`, `count`, `outline`, `callers`, `context` and `query`, which change nothing. What takes several places gets them all at once. What takes one name, as `callers`, runs for each name found, at most 20, under a line `# orders.total`.
- **What is passed on** is the place of a declaration that `find` lists, and the whole function that a use `callers` lists is in. When nothing was found, the answer says so, and the commands after the `|` don't run.
- **The signs stand alone,** with a space on both sides, outside quotes: `f ^(get|set)_` is one command with a pattern.
- **An `eval` with no quotes around its expression** takes the rest of the line, as `|>` and `&&` may be part of it: put it last, or in quotes.
- **The commands** are those `kavach mcp` offers (13.8), which takes such a line as its `cmd` too. The first `edit` reads the new code.
- **Before the answer of each** is a line `> t orders`, when there are several that aren't joined by a `|`. The exit code is the last one's that ran.
