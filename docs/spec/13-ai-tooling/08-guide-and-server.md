# 13.8 One guide and one server for every AI tool

- **`llms.txt`:** a compact guide to the whole language, generated from this spec, under 4,000 tokens. An assistant reads it once instead of the full spec.
- **`kavach mcp`:** a Model Context Protocol server, so any AI assistant can use the commands of this chapter directly. It runs locally; code never leaves the machine.

It has **one tool, `kavach`**, so its description is read once, not once for each command:

| Argument | Is |
|---|---|
| `cmd` | The command as it is typed, without `kavach`: `r orders.total`, `t orders`, `mv shop.cart store.basket`; or several, `f total \| r` (13.15) |
| `code` | What the command reads from standard input: the new code of `e` (13.13) |
| `dir` | The folder to run it in, when that isn't the server's own |

- **It takes** `outline`, `find`, `callers`, `read`, `count`, `query`, `context`, `edit`, `rename`, `move`, `delete`, `check`, `run`, `test`, `eval`, `output`, `fix` and `fmt`, and their short forms. What answers for a person or costs money isn't offered: `approve`, `deny`, `test --real-ai`.
- **`check`, `run`, `test` and `eval` give short answers** (13.14), and a program that goes on is stopped after 30 seconds: a model's code that never ends must not hold the server.
- **An answer is an error** when the command's exit code isn't 0, and has what the command printed.
