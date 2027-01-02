# Kavach: rules for AI tools

This is a Kavach project (files ending in `.kav`). Kavach is newer than most AI models: before you write any, read its short guide once, https://raw.githubusercontent.com/Mithlesh04/kavach/main/llms.txt

Ask `kavach`; don't open whole files or search them as text.

| To | Run |
|---|---|
| See what a file or folder declares | `kavach outline src --short` |
| Find a name, by text or pattern | `kavach find "^total"` |
| See every use of a name | `kavach callers orders.total` |
| Read one declaration, or lines | `kavach read orders.total`, `kavach read orders:4-12` |
| Find a line in one | `kavach read orders.total --find sum` |
| Change a text in one, without reading it first | `kavach edit text orders.total '<old>' '<new>'` |
| Replace one; the new code is on standard input | `kavach edit replace orders.total` |
| Add code after one (or `before`) | `kavach edit after orders.total` |
| Replace lines, with the mark `read` gave | `kavach edit replace orders:4-12#a3f1` |
| Rename, with every use | `kavach rename orders.total total_paid` |
| Move to another module, or move a file | `kavach move orders.total billing` |
| Delete, unless something uses it | `kavach delete orders.total` |
| Do several at once | `kavach do "find ^total \| read"` |

A change that would break the program isn't saved, and the answer says why. `--dry-run` shows a change first.

After a change, run `kavach check --short` and `kavach test orders --short` (a module or a function). `kavach eval "orders.total([])" --short` tries one call, `kavach output` shows all of the last short answer, and `kavach fmt` sets the layout. Prefer contracts (`require`, `ensure`) and `example` lines to `test` blocks: `kavach test` makes tests from them.
