# How the commands that find and change code work

`outline`, `read`, `find`, `callers`, `count`, `query`, `context`, `edit`, `rename`, `move`, `delete`, `do` and the MCP tool, from the inside. What they do is in [spec 13](../spec/13-ai-tooling/README.md); why they are as they are, in [decision 0333](../decisions/0333-places-for-ai-tools.md); the other commands, in [commands.md](commands.md).

They are made for AI assistants first, so three things decide the design:

1. **Few tokens.** An answer is a place and a line of code, not a file.
2. **Never wrong.** A change is compiled before it is saved, and every name must still mean what it meant. If that can't be shown, nothing changes.
3. **Fast.** A command that can answer from the text alone doesn't start the compiler.

## Two ways to answer

| | From the syntax | From the compiler |
|---|---|---|
| Commands | `outline`, `read`, `count`, `find` | `callers`, `query uses`, `fails`, `type`, `context`, and every change |
| Reads | The files, parsed one by one | Whole programs, resolved and checked |
| With errors in the code | Works | Refused: a use could be missed |
| On 2,140 files (Windows, 2027-01-01) | 0.04 s | `callers` 0.6 s, `rename` 1 s, `add-param` about 3 s |

The first kind is in `tools/ai`. The second is in `tools/lsp/src/refactor/`, as the editor's rename needs it too; `tools/ai` only turns the words into calls and the results into short answers.

## From a name to a place

Everything starts with a **place**: `orders.total`, `orders:12-18#c86b`, `total/body`.

```
 "orders.total/body"
        │
        ▼
 files.rs ....... the files of the project and its workspace, each with its module's name
        │
        ▼
 places.rs ...... which file, which declaration (from the parsed file)
        │
        ├─► parts.rs ..... /doc, /sig, /body
        ├─► clauses.rs ... /require, /example, Order/invariant, orders/use
        └─► sections.rs .. a heading in Markdown, a table in TOML
        │
        ▼
 Place { file, text, from, to, … } ── bytes `from..to` of the file's text
```

- **Files.** `files` finds the project, its workspace, all their members, and the packages of the folder a `path` dependency joins to them (`nearby.rs` of the driver). In no project it takes the current folder's `.kav` files. When two packages have the same name, the package you are in wins.
- **Names.** A name may be as short as it is clear. When it could be several, the command lists them and stops. It never picks one.
- **A clause that isn't there** is an empty place where the first would go. This is how `edit before total/require` can add the first one. Reading it says that there is none.
- **Secrets.** Of a `.env` file only the names are shown (`Place::to_show`).

### The mark

`orders:12-18#c86b`: the four digits are a hash of those lines' text. A change by line numbers must give the mark back. If the lines changed since they were read, the mark differs, and the command refuses and shows the lines as they are now (`marks.rs`). So an assistant can't overwrite what it has not seen. Changes by name need no mark, as a name finds its declaration wherever it is now.

Four digits are enough: the mark guards against a mistake about one known place, not against somebody who wants to fool it.

`orders:12-18#c86b/15` is line 15 of those that were read, so one read is enough for several changes.

## Finding

| Command | How |
|---|---|
| `find` | Each file is parsed, and its declarations and variables compared with the text or pattern. `--comments` looks in comments instead |
| `callers` | First the syntax: if nothing is named so, it says so at once. Then the programs are compiled, and the answer is every place a rename would change |
| `query uses`, `fails`, `type`, and `context` | From the **index** |

**The index** (`index.rs`, `store.rs`) holds each declaration and each use of a checked program, in `.kavach/index`. It carries a stamp: the compiler's version, and a hash of `kavach.toml` and of every file. If the stamp still fits, the answer needs no compile; if not, the program is checked and the index written again. It is written beside and renamed, so another command never reads half of it. It is only a cache: deleting it loses nothing.

## Changing code by place: `edit`

`tools/ai/src/edit.rs`, then `refactor/written.rs`:

1. **Plan.** Each change finds its place and becomes an edit: bytes that go, text that comes. New code gets the indent of where it goes and the file's own line ends. Two changes of the same lines are refused.
2. **New texts.** The edits are applied in memory. Everything outside them stays as it was, byte by byte.
3. **Compile.** Every program of the workspace that has one of these files is compiled with the new texts.
4. **Compare.** The change is refused when it brings an error the program didn't have. Errors that were there already are allowed, so that broken code can be repaired step by step; the answer says how many are left.
5. **Save**, all files or none.

`edit -` takes several changes at once, in this same way: they are checked together, so a function and its callers can change in one call. `--dry-run` stops before step 5 and shows the lines that would go and come.

`edit text` (`swap.rs`) finds the old text in its place, looking at every position, so that `a, a` counts twice in `a, a, a`. When it is there exactly once, as whole words, the lines that hold it become a `replace` of those lines, with their mark, and go the same way.

## Changes that reach every use

`rename`, `edit add-param`, `move` and `delete` find the other places themselves. All are in `tools/lsp/src/refactor/`.

### 1. Which programs

A workspace has many programs, and compiling each takes most of the time. `programs_with` reads their files first and keeps the programs whose own code has the name's text. Test files that don't have it are left out too, as no other file can use a test file. Up to 8 programs are compiled at once.

If none has the name, all are compiled, so that the message can say what was meant.

If a program has errors, the change is refused, as a use could be missed.

### 2. Every use

| Found by | What |
|---|---|
| The resolver | Each name, and the declaration it means |
| The checker | Methods called on a value: `order.total()` |
| `related.rs` | What neither table has: the same method in an interface and in each type that has it, a capability's method in a `can` or a `limit`, a field in an `invariant` |
| `names.rs`, `pattern_names.rs` | Named arguments, and fields in patterns: `const { amount } = order` |
| `locals.rs` | Variables: `total.sum`, `total.sum:12`, `total.sum:12:20` |

It never looks for the text of a name to change it. A different `total` in another module, or the word in a comment, stays as it is.

A name often isn't just replaced. After `rename Order.amount price`, the pattern `{ amount }` becomes `{ price: amount }`, as the variable keeps its name.

### 3. Edits

An edit belongs to a file and its bytes. Two programs of a workspace may write one file's path in two ways (`../bags/src/lib.kav` and `src/lib.kav`), so `list_of` compares the files, not the text of their paths. Without this, a file had two lists of edits, and only one was made.

### 4. Two checks

After the edits are made in memory, each program is compiled again.

- **No new error** (`compared`). Errors are compared by their code and the text they point at, not by their lines, as lines move.
- **Every name means the same** (`same_everywhere` in `kept.rs`, `same_meaning` in `shifted.rs`). This is the check that matters most. Renaming `price` to `total` can compile well and still be wrong, when a `total` nearby now takes its place. So each name of the old program is followed to where it is in the new one, and must lead to the same declaration.

Either one refuses the change, with what stands in the way.

### What each one adds

| Command | File | Also |
|---|---|---|
| `rename` | `refactor.rs`, `edits.rs` | Refuses a name that is taken. Notes that a renamed field changes the JSON |
| `edit add-param` | `params.rs`, `arguments.rs` | Adds the value to each call, by name: `total(3, rate: 5)`. Without a value or a default, it says how many calls need one |
| `delete` of a parameter | `params.rs` | Takes the argument out of each call. Refused while the body uses the parameter. Notes each call that an argument no longer makes, such as `next()` |
| `move` of a file | `moves.rs`, `own_files.rs` | The tests beside it and its found cases move too. Every `use`, `kavach.toml` setting and embedded path follows |
| `move` of a declaration | `relocate.rs` | `brought.rs` and `arrive.rs`: the `use` lines it needs there, and those that go from its old file. `follow.rs`: every place that names it. It becomes `pub` when another module needs it |
| `delete` of a file | `deletes.rs` | Refused while something that stays uses it |
| `delete` of a declaration | `tools/ai/src/moves.rs` | It is an `edit` that takes the lines out, so a use that is left is an error, and refuses it |

**When a change is refused, it is often right.** A function given by name to a web server must have the type the server wants, so adding a parameter to it can't work. The answer shows the compiler's own error.

## Saving, all or nothing

`refactor/saved.rs`. A command can be killed at any moment, and another may run at the same time.

1. **Take turns.** A lock on `.kavach/edit.lock`, held while saving.
2. **Look again.** If a file isn't as it was when the change was worked out, nothing is saved.
3. **Write down what was.** With more than one file, `.kavach/undo.json` gets each file's old and new text, and each move. What is deleted is first moved to `.kavach/gone`.
4. **Write each file whole.** The new text goes to `.kavach/saving`, is flushed to the disk, and is renamed over the old one. A file always holds the old text or the new, never a part.
5. **Done.** `undo.json` is deleted. From here on the change counts.

If a write fails, the old texts are put back at once. If the command was killed, `undo.json` is still there, and **the next `kavach` command of any kind** puts the files back before it does anything else, and says so. A file that somebody changed since keeps that change, and is named.

## Several commands in one call: `do` and MCP

`kavach do "f ^total | r"` and the MCP tool share `tools/ai/src/line.rs`:

1. The line is cut at `|`, `&&` and `;` that stand alone outside quotes.
2. Every command is checked before the first one runs: it must be on the list `COMMANDS`, and after a `|` on the list of those that change nothing.
3. Each runs as a `kavach` process of its own. They share nothing but the disk, so a command does the same in a line as alone.
4. After a `|`, the next command gets the places or names in the last answer. Commands that take one name run once for each, at most 20.

`kavach mcp` (`mcp.rs`) speaks JSON-RPC on standard input and output, a message per line. It offers **one** tool with a `cmd`, instead of one tool per command: an assistant reads every tool's description at the start of each session, and one costs far fewer tokens. `approve`, `add` and `--real-ai` aren't offered: a person decides those.

## What makes it fast

| What | Where |
|---|---|
| The text is asked first: a file without the name needs no parse, a program without it no compile | `writes`, `programs_with`, `callers` |
| Files are read 16 at a time, programs compiled 8 at a time | `at_once.rs` |
| Two paths are compared by their last part first, as asking the system about a file is slow | `same_file` in `navigate.rs` |
| The old program is compiled only when the new one has errors (`edit`) | `written.rs` |
| The index | `store.rs` |
| Windows libraries are loaded when first used | `tools/cli/build.rs` |

On a workspace of 2,140 files these took `rename` from 8.7 s to 1 s, and `read` from 0.28 s to 0.04 s.

## How we know it is right

| Test | What it does |
|---|---|
| `tools/cli/tests/moves.rs` | Makes projects, then moves, renames, and adds and removes parameters at random. After each change the program must do what it did before. `KAVACH_MOVES=30000` runs 30,000 of each |
| `tools/cli/tests/rename.rs`, `rename_variables.rs`, `change_params.rs`, `move_delete.rs` | Cases by hand: what follows, and what is refused |
| `tools/cli/tests/do_several.rs`, `mcp.rs` | Several commands in one call |
| `tools/ai/tests/` | Places, clauses, finding and edits, over real code |
| `saved.rs`, its own tests | A change cut off after any number of files is put back |
| `tests/usage/kavach-cli/` | One case per way to use each command |

Real packages are the best test. Adding a parameter was right in every generated project, and was refused too often in a real workspace: two paths for one file, and generic calls. So a change here is tried on a copy of a real workspace too, never on the workspace itself.

## Limits

- **A name inside text isn't seen**: a string that holds a function's name, or a field's name in JSON from elsewhere. `rename` notes the JSON case.
- **Only `.kav` files are changed**, and the paths in `kavach.toml` that a move touches. Markdown, TOML and `.env` files can be listed and read.
- **Another repository isn't seen.** A `pub(out)` name may be used there; `kavach api check` finds what would break.
- **The interpreter isn't asked.** The checks prove that every name means the same, not that the program gives the same answer. Run the tests after a change: `kavach do "rename total sum && t"`.
