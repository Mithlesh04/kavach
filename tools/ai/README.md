# tools/ai (`kavach-ai`)

Tools that let AI assistants **ask the compiler instead of reading files** ([spec chapter 13](../../docs/spec/13-ai-tooling/README.md), [decision 0015](../../docs/decisions/0015-token-efficient-ai-tooling.md)). The goal: 90% fewer tokens for the same task. How they work inside: [code-commands.md](../../docs/architecture/code-commands.md).

```
kavach outline shop.kav                     # declarations without function bodies
kavach read orders.total_paid cart:3-9       # the code of any place, with its lines (13.13)
kavach count src                            # lines of code, of comments and blank
kavach callers total_paid shop.kav          # every place a name is used
kavach query uses Payments shop.kav         # functions that can touch a capability
kavach query fails ShopError shop.kav       # functions that can fail with an error type
kavach query type Order shop.kav            # one type's fields, variants and methods
kavach find refund shop.kav                 # declarations, variables and tests by name
kavach check --format json shop.kav         # one compact JSON line per message
kavach context pay shop.kav --budget 2000   # pay's code plus the outlines of what it uses
kavach context orders.refund                # in a project: no file, answers from .kavach/index
kavach rename Order.amount total             # a declaration and every use of it
kavach edit replace total_paid < new_fn.kav  # any place: also before, after, delete (13.13)
kavach mcp                                  # all of the above, for AI assistants over MCP
```

## Connect an AI assistant (MCP)

Install the CLI (`cargo install --path tools/cli`), then register the server with your assistant. For Claude Code:

```
claude mcp add kavach -- kavach mcp
```

The server has one tool, `kavach`, which takes a command as it is typed: `r orders.total`, `t orders` (spec 13.8). It runs this same `kavach` on this machine.

## llms.txt

[llms.txt](../../llms.txt) at the repository root is the whole language in about 2,150 tokens, against about 215,000 for the full spec (99% fewer). A test keeps it under 4,000 tokens and checks that every code block in it parses.

`outline` keeps doc comments, signatures, contracts and examples, which is everything a caller needs, and replaces bodies with `{ … }`. On `examples/03-errors` it is 23% of the file. `--short` gives one line for each declaration.

**The index (spec 13.9):** `query` and `context` answer from an index of every declaration and reference. A project keeps it in `.kavach/index` and checks the program again only when a file or `kavach.toml` changed (compared by hash), so in a project they need no file. A single file outside a project is checked on every call.

Messages carry their fix where the compiler knows one (13.6). Every tool that takes a path, here and in the CLI, compiles it as `kavach check` does (`kavach_pipeline::check_file`, [compiler/pipeline](../../compiler/pipeline/README.md)): with the project's other files, `kavach.toml` and dependencies, so MCP's `kavach_check` says what `kavach check` says.

**Next (spec 13.11):** refreshing the index file by file as files change, then the token benchmark.

| File | Job |
|---|---|
| `src/outline.rs` | `outline`, `outline_item` |
| `src/short.rs` | `outline --short`: one line for each declaration |
| `src/places.rs`, `src/parts.rs`, `src/clauses.rs` | A place (13.13) and the part of a file it names: a declaration, its signature or body, one kind of its clauses |
| `src/files.rs` | The `.kav` files places are looked up in |
| `src/sections.rs` | The headings of a Markdown file and the tables of a TOML file |
| `src/read.rs`, `src/kinds.rs` | `read` and `count`; `count --kinds` |
| `src/edit.rs` | `edit`: changes by place |
| `src/marks.rs` | The mark that lines need to be changed |
| `src/moves.rs` | `move` and `delete` of files, folders and declarations |
| `src/swap.rs` | `edit text`: one text of a place for another |
| `src/find.rs`, `src/callers.rs` | `find` and `callers` |
| `src/query.rs` | `query`: uses, fails, type |
| `src/types.rs` | `query type` for a built-in type and for a variable at a line (`total:12`) |
| `src/json.rs` | Messages as JSON lines |
| `src/context.rs` | `context`: a declaration plus what it uses, within a token budget |
| `src/index.rs` | `Index`: the declarations and references of a checked program |
| `src/store.rs` | `index_for`: a project's index in `.kavach/index`, rebuilt when a file changed |
| `src/evaluate.rs` | The modules an expression of `kavach eval` names (13.14) |
| `src/part_tests.rs` | Which tests a place has, for `kavach test <place>` (13.14) |
| `src/mcp.rs` | `serve`: the MCP server (JSON-RPC over stdin/stdout) |
| `tests/tools.rs` | Exact expected answers for each tool |
| `tests/places.rs`, `tests/edit.rs`, `tests/find.rs`, `tests/swap.rs` | Every declaration of the standard library, examples and tests read, changed and looked up; one file in 40 unless `KAVACH_EVERY` is set |
| `tests/index.rs` | The index is saved, used, rebuilt; names with their module |
| `tests/mcp.rs` | The MCP protocol; the tool itself runs in `tools/cli/tests/mcp.rs` |
| `tests/llms.rs` | `llms.txt` stays small, and its code parses |
